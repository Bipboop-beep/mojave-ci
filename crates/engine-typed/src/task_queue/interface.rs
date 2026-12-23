//! `TaskQueueInterface` (`fallout_misc/taskqueueinterface.rs`): the two queues, the active one,
//! `QueueIfActive` and the task producers that pack a 32-byte record and dispatch it.

use super::FAMILY;
use crate::image;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet;
use engine_core::{args, entry, typed_call, Engine};

image! {
    /// `TaskQueueInterface` (Xbox PDB), verified by 0087a670's PC stores.
    pub struct TaskQueueInterface / TaskQueueInterfaceImage: 0x10 {
        0x00 pQueue: Ptr,
        0x04 pSecondaryQueue: Ptr,
        0x08 pActiveQueue: Ptr,
        0x0C iProcessingThread: u32,
    }
}

/// Build the exe's local task record, retaining only the fields the caller writes.
/// `write_fields` includes its calls before the record is dispatched.
fn with_task(
    e: &mut Engine,
    this: Ptr<TaskQueueInterface>,
    tag: u32,
    write_fields: impl FnOnce(&mut Engine, Ptr),
) {
    e.with_stack(0x20, |e, task| {
        e.mem.set_u32(task.addr(), tag);
        write_fields(e, task);
        typed_call!(FAMILY, 0x0087_d160, queue_if_active(e, this, task));
    });
}

fn with_task_if_target(e: &mut Engine, this: Ptr<TaskQueueInterface>, object: Ptr) {
    e.with_stack(0x20, |e, task| {
        e.mem.set_u32(task.addr(), 0x12);
        let target = crate::forms::unplaced_a_005::read_word_24(e, object);
        let actor = typed_call!(
            crate::magic::FAMILY,
            0x0082_2b40,
            crate::magic::magic_target::target_as_actor(e, crate::word_as(target))
        );
        if actor != 0 {
            let target = crate::forms::unplaced_a_005::read_word_24(e, object);
            let actor = typed_call!(
                crate::magic::FAMILY,
                0x0082_2b40,
                crate::magic::magic_target::target_as_actor(e, crate::word_as(target))
            );
            if e.vcall(actor, 0x1d0, &[]).u32() == 0 {
                return;
            }
        }
        e.mem.set_u32(task.addr() + 4, object.addr());
        typed_call!(FAMILY, 0x0087_d160, queue_if_active(e, this, task));
    });
}

// Typed from 0087a670
pub fn fn_0087a670(
    e: &mut Engine,
    this: Ptr<TaskQueueInterface>,
    first: Ptr,
    second: Ptr,
) -> Ptr<TaskQueueInterface> {
    e.set(this, TaskQueueInterface::pQueue, first);
    e.set(this, TaskQueueInterface::pSecondaryQueue, second);
    e.set(this, TaskQueueInterface::iProcessingThread, 0);
    let first = e.get(this, TaskQueueInterface::pQueue);
    e.set(this, TaskQueueInterface::pActiveQueue, first);
    this
}

// Typed from 0087a890
/// Forwards the argument through the object's virtual slot +4.
pub fn fn_0087a890(e: &mut Engine, this: Ptr, argument: u32) -> u8 {
    e.vcall(this.addr(), 4, &args![argument]).u8()
}

// Typed from 0087d160
pub fn queue_if_active(e: &mut Engine, this: Ptr<TaskQueueInterface>, task: Ptr) {
    if e.global::<u8>(0x011a31f4) == 0 {
        engine_core::typed_call!(
            crate::task_queue::FAMILY,
            0x0087_b990,
            crate::task_queue::unpack::task_queue_interface_task_unpack_func(
                e,
                crate::word_as(task)
            )
        );
    } else {
        let queue = Ptr::new(typed_call!(
            leaf::FAMILY,
            0x0044_ddc0,
            leaf::word_at_8(e, this)
        ));
        if typed_call!(FAMILY, 0x0087_a890, fn_0087a890(e, queue, task.addr())) == 0 {
            e.call(0x00fd_f0c8, &[]);
        }
    }
}

// Typed from 0087aa40
pub fn task_queue_interface_queue_weapon_fire(
    e: &mut Engine,
    this: Ptr<TaskQueueInterface>,
    argument_1: u32,
    argument_2: u32,
) {
    with_task(e, this, 0x20, |e, task| {
        e.mem.set_u32(task.addr() + 4, argument_1);
        e.mem.set_u32(task.addr() + 8, argument_2);
    });
}

// Typed from 0087aa90
/// Packs tag 0x04 and dispatches the task.
pub fn fn_0087aa90(e: &mut Engine, this: Ptr<TaskQueueInterface>) {
    with_task(e, this, 0x4, |_, _| {});
}

// Typed from 0087ac00
pub fn task_queue_interface_queue_node_attach(
    e: &mut Engine,
    this: Ptr<TaskQueueInterface>,
    argument_1: Ptr,
    argument_2: Ptr,
    argument_3: u8,
    argument_4: u8,
) {
    with_task(e, this, 0x7, |e, task| {
        e.mem.set_u32(task.addr() + 4, argument_1.addr());
        e.mem.set_u32(task.addr() + 8, argument_2.addr());
        e.mem.set_u8(task.addr() + 12, argument_3);
        e.mem.set_u8(task.addr() + 16, argument_4);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0040_f6e0,
            crate::dispatch::refs::add_reference(e, crate::word_as(argument_1))
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0040_f6e0,
            crate::dispatch::refs::add_reference(e, crate::word_as(argument_2))
        );
    });
}

// Typed from 0087ac60
pub fn fn_0087ac60(e: &mut Engine, this: Ptr<TaskQueueInterface>, argument_1: Ptr) {
    if argument_1.is_null() {
        return;
    }
    with_task(e, this, 0x8, |e, task| {
        e.mem.set_u32(task.addr() + 4, argument_1.addr());
        typed_call!(
            crate::dispatch::FAMILY,
            0x0040_f6e0,
            crate::dispatch::refs::add_reference(e, crate::word_as(argument_1))
        );
    });
}

// Typed from 0087acb0
pub fn fn_0087acb0(e: &mut Engine, this: Ptr<TaskQueueInterface>, argument_1: Ptr) {
    if argument_1.is_null() {
        return;
    }
    with_task(e, this, 0x2f, |e, task| {
        e.mem.set_u32(task.addr() + 4, argument_1.addr());
        typed_call!(
            crate::dispatch::FAMILY,
            0x0040_f6e0,
            crate::dispatch::refs::add_reference(e, crate::word_as(argument_1))
        );
    });
}

// Typed from 0087ad00
pub fn fn_0087ad00(
    e: &mut Engine,
    this: Ptr<TaskQueueInterface>,
    argument_1: Ptr,
    argument_2: u32,
) {
    if argument_1.is_null() {
        return;
    }
    with_task(e, this, 0x9, |e, task| {
        e.mem.set_u32(task.addr() + 4, argument_1.addr());
        e.mem.set_u32(task.addr() + 8, argument_2);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0040_f6e0,
            crate::dispatch::refs::add_reference(e, crate::word_as(argument_1))
        );
    });
}

// Typed from 0087ad50
pub fn fn_0087ad50(e: &mut Engine, this: Ptr<TaskQueueInterface>, argument_1: Ptr) {
    if argument_1.is_null() {
        return;
    }
    with_task(e, this, 0xa, |e, task| {
        e.mem.set_u32(task.addr() + 4, argument_1.addr());
        typed_call!(
            crate::dispatch::FAMILY,
            0x0040_f6e0,
            crate::dispatch::refs::add_reference(e, crate::word_as(argument_1))
        );
    });
}

// Typed from 0087ae10
pub fn fn_0087ae10(
    e: &mut Engine,
    this: Ptr<TaskQueueInterface>,
    argument_1: u32,
    argument_2: Ptr,
) {
    if argument_2.is_null() {
        return;
    }
    with_task(e, this, 0x11, |e, task| {
        e.mem.set_u32(task.addr() + 4, argument_1);
        e.mem.set_u32(task.addr() + 8, argument_2.addr());
        typed_call!(
            crate::task_queue::FAMILY,
            0x0087_adf0,
            crate::task_queue::interface::fn_0087adf0(e, crate::word_as(argument_2))
        );
    });
}

// Typed from 0087af50
pub fn fn_0087af50(
    e: &mut Engine,
    this: Ptr<TaskQueueInterface>,
    argument_1: Ptr,
    argument_2: f32,
    argument_3: u8,
) {
    if argument_1.is_null() {
        return;
    }
    with_task(e, this, 0xd, |e, task| {
        e.mem.set_u32(task.addr() + 4, argument_1.addr());
        e.mem.set_f32(task.addr() + 8, x87_quiet(argument_2));
        e.mem.set_u8(task.addr() + 12, argument_3);
    });
}

// Typed from 0087afa0
pub fn fn_0087afa0(e: &mut Engine, this: Ptr<TaskQueueInterface>, argument_1: Ptr, argument_2: u8) {
    if argument_1.is_null() {
        return;
    }
    with_task(e, this, 0x30, |e, task| {
        e.mem.set_u32(task.addr() + 4, argument_1.addr());
        e.mem.set_u8(task.addr() + 8, argument_2);
    });
}

// Typed from 0087aff0
pub fn task_queue_interface_queue_actor_kill(
    e: &mut Engine,
    this: Ptr<TaskQueueInterface>,
    argument_1: Ptr,
    argument_2: Ptr,
    argument_3: u32,
) {
    if argument_1.is_null() {
        return;
    }
    with_task(e, this, 0xe, |e, task| {
        e.mem.set_u32(task.addr() + 4, argument_1.addr());
        e.mem.set_u32(task.addr() + 8, argument_2.addr());
        e.mem.set_u32(task.addr() + 12, argument_3);
    });
}

// Typed from 0087b040
pub fn fn_0087b040(
    e: &mut Engine,
    this: Ptr<TaskQueueInterface>,
    argument_1: Ptr,
    argument_2: u8,
    argument_3: u8,
) {
    if argument_1.is_null() {
        return;
    }
    with_task(e, this, 0xf, |e, task| {
        e.mem.set_u32(task.addr() + 4, argument_1.addr());
        e.mem.set_u8(task.addr() + 8, argument_2);
        e.mem.set_u8(task.addr() + 12, argument_3);
    });
}

// Typed from 0087b090
pub fn task_queue_interface_queue_actor_knock_explosion(
    e: &mut Engine,
    this: Ptr<TaskQueueInterface>,
    argument_1: Ptr,
    argument_2: f32,
    argument_3: f32,
    argument_4: f32,
    argument_5: f32,
) {
    if argument_1.is_null() {
        return;
    }
    with_task(e, this, 0x10, |e, task| {
        e.mem.set_u32(task.addr() + 4, argument_1.addr());
        e.mem.set_f32(task.addr() + 8, x87_quiet(argument_2));
        e.mem.set_f32(task.addr() + 12, x87_quiet(argument_3));
        e.mem.set_f32(task.addr() + 16, x87_quiet(argument_4));
        e.mem.set_f32(task.addr() + 20, x87_quiet(argument_5));
    });
}

// Typed from 0087ada0
pub fn fn_0087ada0(
    e: &mut Engine,
    this: Ptr<TaskQueueInterface>,
    argument_1: u32,
    argument_2: Ptr,
) {
    if argument_2.is_null() {
        return;
    }
    with_task(e, this, 0xb, |e, task| {
        e.mem.set_u32(task.addr() + 4, argument_1);
        e.mem.set_u32(task.addr() + 8, argument_2.addr());
        typed_call!(FAMILY, 0x0087_adf0, fn_0087adf0(e, argument_2));
    });
}

// Typed from 0087adf0
/// Passes the embedded member at +0x60 to 0040b460 (cdecl).
pub fn fn_0087adf0(e: &mut Engine, object: Ptr) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_b460,
        crate::dispatch::refs::increment(e, crate::word_as(object.addr().wrapping_add(0x60)))
    );
}

// Typed from 0087ae60
pub fn fn_0087ae60(e: &mut Engine, this: Ptr<TaskQueueInterface>, object: Ptr) {
    if !object.is_null() && e.vcall(object.addr(), 0x220, &[]).u8() != 0 {
        with_task(e, this, 0x0c, |e, task| {
            e.mem.set_u32(task.addr() + 4, object.addr());
        });
    }
}

// Typed from 0087aec0
pub fn fn_0087aec0(e: &mut Engine, this: Ptr<TaskQueueInterface>, object: Ptr) {
    if object.is_null() {
        return;
    }
    with_task_if_target(e, this, object);
}

// Typed from 0087b0f0
pub fn fn_0087b0f0(e: &mut Engine, this: Ptr<TaskQueueInterface>, argument_1: Ptr) {
    if argument_1.is_null() {
        return;
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_f6e0,
        crate::dispatch::refs::add_reference(e, crate::word_as(argument_1))
    );
    with_task(e, this, 0x13, |e, task| {
        e.mem.set_u32(task.addr() + 4, argument_1.addr());
    });
}

// Typed from 0087b140
pub fn task_queue_interface_queue_havok_remove(
    e: &mut Engine,
    this: Ptr<TaskQueueInterface>,
    argument_1: Ptr,
) {
    if argument_1.is_null() {
        return;
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_f6e0,
        crate::dispatch::refs::add_reference(e, crate::word_as(argument_1))
    );
    with_task(e, this, 0x14, |e, task| {
        e.mem.set_u32(task.addr() + 4, argument_1.addr());
    });
}

// Typed from 0087b190
pub fn fn_0087b190(e: &mut Engine, this: Ptr<TaskQueueInterface>, argument_1: Ptr) {
    if argument_1.is_null() {
        return;
    }
    with_task(e, this, 0x2c, |e, task| {
        e.mem.set_u32(task.addr() + 4, argument_1.addr());
    });
}

// Typed from 0087b1e0
pub fn task_queue_interface_queue_havok_motion_change(
    e: &mut Engine,
    this: Ptr<TaskQueueInterface>,
    argument_1: Ptr,
    argument_2: u32,
) {
    if argument_1.is_null() {
        return;
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_f6e0,
        crate::dispatch::refs::add_reference(e, crate::word_as(argument_1))
    );
    with_task(e, this, 0x22, |e, task| {
        e.mem.set_u32(task.addr() + 4, argument_1.addr());
        e.mem.set_u32(task.addr() + 8, argument_2);
    });
}

// Typed from 0087b230
/// Packs tag 0x2D and dispatches the task.
pub fn fn_0087b230(e: &mut Engine, this: Ptr<TaskQueueInterface>, argument_1: u32) {
    with_task(e, this, 0x2d, |e, task| {
        e.mem.set_u32(task.addr() + 4, argument_1);
    });
}

// Typed from 0087b270
/// Packs tag 0x29 and dispatches the task.
pub fn fn_0087b270(e: &mut Engine, this: Ptr<TaskQueueInterface>, argument_1: u32) {
    with_task(e, this, 0x29, |e, task| {
        e.mem.set_u32(task.addr() + 4, argument_1);
    });
}

// Typed from 0087b300
pub fn task_queue_interface_queue_havok_adjust_force_add_count(
    e: &mut Engine,
    this: Ptr<TaskQueueInterface>,
    argument_1: Ptr,
    argument_2: u8,
    argument_3: u8,
    argument_4: u8,
) {
    with_task(e, this, 0x31, |e, task| {
        e.mem.set_u32(task.addr() + 4, argument_1.addr());
        e.mem.set_u8(task.addr() + 8, argument_2);
        e.mem.set_u8(task.addr() + 12, argument_3);
        e.mem.set_u8(task.addr() + 16, argument_4);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0040_f6e0,
            crate::dispatch::refs::add_reference(e, crate::word_as(argument_1))
        );
    });
}

// Typed from 0087b360
pub fn task_queue_interface_queue_attach_weapon(
    e: &mut Engine,
    this: Ptr<TaskQueueInterface>,
    argument_1: u32,
    argument_2: u32,
) {
    with_task(e, this, 0x15, |e, task| {
        e.mem.set_u32(task.addr() + 4, argument_1);
        e.mem.set_u32(task.addr() + 8, argument_2);
    });
}

// Typed from 0087b3b0
/// Packs tag 0x16 and dispatches the task.
pub fn fn_0087b3b0(
    e: &mut Engine,
    this: Ptr<TaskQueueInterface>,
    argument_1: u32,
    argument_2: u32,
) {
    with_task(e, this, 0x16, |e, task| {
        e.mem.set_u32(task.addr() + 4, argument_1);
        e.mem.set_u32(task.addr() + 8, argument_2);
    });
}

// Typed from 0087b400
pub fn task_queue_interface_queue_set_3d_null(
    e: &mut Engine,
    this: Ptr<TaskQueueInterface>,
    argument_1: u32,
) {
    with_task(e, this, 0x17, |e, task| {
        e.mem.set_u32(task.addr() + 4, argument_1);
    });
}

// Typed from 0087b440
pub fn task_queue_interface_queue_dismember_limb(
    e: &mut Engine,
    this: Ptr<TaskQueueInterface>,
    argument_1: u32,
    argument_2: u32,
    argument_3: u32,
    argument_4: u8,
    argument_5: u8,
) {
    with_task(e, this, 0x18, |e, task| {
        e.mem.set_u32(task.addr() + 4, argument_1);
        e.mem.set_u32(task.addr() + 8, argument_2);
        e.mem.set_u32(task.addr() + 12, argument_3);
        e.mem.set_u8(task.addr() + 16, argument_4);
        e.mem.set_u8(task.addr() + 20, argument_5);
    });
}

// Typed from 0087b4a0
/// Packs tag 0x19 and dispatches the task.
pub fn fn_0087b4a0(
    e: &mut Engine,
    this: Ptr<TaskQueueInterface>,
    argument_1: u32,
    argument_2: u32,
    argument_3: f32,
) {
    with_task(e, this, 0x19, |e, task| {
        e.mem.set_u32(task.addr() + 4, argument_1);
        e.mem.set_u32(task.addr() + 8, argument_2);
        e.mem.set_f32(task.addr() + 12, x87_quiet(argument_3));
    });
}

// Typed from 0087b4f0
/// Packs tag 0x1A and dispatches the task.
pub fn fn_0087b4f0(
    e: &mut Engine,
    this: Ptr<TaskQueueInterface>,
    argument_1: u32,
    argument_2: u32,
    argument_3: f32,
) {
    with_task(e, this, 0x1a, |e, task| {
        e.mem.set_u32(task.addr() + 4, argument_1);
        e.mem.set_u32(task.addr() + 8, argument_2);
        e.mem.set_f32(task.addr() + 12, x87_quiet(argument_3));
    });
}

// Typed from 0087b540
/// Packs tag 0x1B and dispatches the task.
pub fn fn_0087b540(e: &mut Engine, this: Ptr<TaskQueueInterface>, argument_1: u32) {
    with_task(e, this, 0x1b, |e, task| {
        e.mem.set_u32(task.addr() + 4, argument_1);
    });
}

// Typed from 0087b580
/// Packs tag 0x1C and dispatches the task.
pub fn fn_0087b580(e: &mut Engine, this: Ptr<TaskQueueInterface>, argument_1: u32) {
    with_task(e, this, 0x1c, |e, task| {
        e.mem.set_u32(task.addr() + 4, argument_1);
    });
}

// Typed from 0087b5c0
pub fn task_queue_interface_queue_character_reset_3d(
    e: &mut Engine,
    this: Ptr<TaskQueueInterface>,
    argument_1: u32,
) {
    with_task(e, this, 0x1d, |e, task| {
        e.mem.set_u32(task.addr() + 4, argument_1);
    });
}

// Typed from 0087b600
pub fn task_queue_interface_queue_set_open_state(
    e: &mut Engine,
    this: Ptr<TaskQueueInterface>,
    argument_1: u32,
    argument_2: u8,
    argument_3: u8,
) {
    with_task(e, this, 0x1e, |e, task| {
        e.mem.set_u32(task.addr() + 4, argument_1);
        e.mem.set_u8(task.addr() + 8, argument_2);
        e.mem.set_u8(task.addr() + 12, argument_3);
    });
}

// Typed from 0087b6b0
pub fn task_queue_interface_queue_actor_set_havok_weapon(
    e: &mut Engine,
    this: Ptr<TaskQueueInterface>,
    object: u32,
    flag_0: u8,
) {
    with_task(e, this, 0x23, |e, task| {
        e.mem.set_u32(task.addr() + 4, object);
        e.mem.set_u8(task.addr() + 8, flag_0);
    });
}

// Typed from 0087b7c0
pub fn task_queue_interface_queue_actor_trigger_pain(
    e: &mut Engine,
    this: Ptr<TaskQueueInterface>,
    object: u32,
    flag_0: u8,
    flag_1: u8,
) {
    with_task(e, this, 0x26, |e, task| {
        e.mem.set_u32(task.addr() + 4, object);
        e.mem.set_u8(task.addr() + 8, flag_0);
        e.mem.set_u8(task.addr() + 12, flag_1);
    });
}

// Typed from 0087b810
pub fn task_queue_interface_queue_actor_apply_critical_stage(
    e: &mut Engine,
    this: Ptr<TaskQueueInterface>,
    object: u32,
) {
    with_task(e, this, 0x27, |e, task| {
        e.mem.set_u32(task.addr() + 4, object);
    });
}

// Typed from 0087b850
pub fn task_queue_interface_queue_actor_reset_loaded_anims(
    e: &mut Engine,
    this: Ptr<TaskQueueInterface>,
    object: u32,
) {
    with_task(e, this, 0x28, |e, task| {
        e.mem.set_u32(task.addr() + 4, object);
    });
}

// Typed from 0087b890
pub fn task_queue_interface_queue_delete_active_effect(
    e: &mut Engine,
    this: Ptr<TaskQueueInterface>,
    object: u32,
) {
    with_task(e, this, 0x2e, |e, task| {
        e.mem.set_u32(task.addr() + 4, object);
    });
}

// Typed from 0087ab50
pub fn fn_0087ab50(e: &mut Engine, _unused_this: Ptr<TaskQueueInterface>, first: u32, second: u32) {
    let enabled = typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, 0x011d_f214u32)
    );
    if e.mem.u8(enabled) != 0 {
        let index = typed_call!(
            crate::save::FAMILY,
            0x0084_5460,
            crate::save::run_00845230::fn_00845460(e, engine_core::Ptr::new(0x011d_f244))
        );
        let entry = typed_call!(
            crate::pathing::FAMILY,
            0x0069_50d0,
            crate::pathing::search::entry_8(
                e,
                engine_core::Ptr::new(0x011d_f244),
                crate::word_as(index)
            )
        );
        e.mem.set_u32(entry, first);
        let entry = typed_call!(
            crate::pathing::FAMILY,
            0x0069_50d0,
            crate::pathing::search::entry_8(
                e,
                engine_core::Ptr::new(0x011d_f244),
                crate::word_as(index)
            )
        );
        e.mem.set_u32(entry.wrapping_add(4), second);
    }
}

// Typed from 0087b2b0
/// Packs tag 0x2A and dispatches the task.
pub fn fn_0087b2b0(e: &mut Engine, this: Ptr<TaskQueueInterface>, argument_1: Ptr) {
    with_task(e, this, 0x2a, |e, task| {
        let value = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, argument_1));
        e.mem.set_u32(task.addr() + 4, value);
    });
}

// Typed from 0087b650
pub fn fn_0087b650(e: &mut Engine, this: Ptr<TaskQueueInterface>, value: u32, vector: Ptr) {
    with_task(e, this, 0x21, |e, task| {
        e.mem.set_u32(task.addr() + 4, value);
        for offset in [0, 4, 8] {
            let value = x87_quiet(e.mem.f32(vector.addr() + offset));
            e.mem.set_f32(task.addr() + 8 + offset, value);
        }
    });
}

// Typed from 0087b700
pub fn fn_0087b700(e: &mut Engine, this: Ptr<TaskQueueInterface>, value: f32, vector: Ptr) {
    with_task(e, this, 0x24, |e, task| {
        e.mem.set_u32(task.addr() + 4, x87_quiet(value).to_bits());
        for offset in [0, 4, 8] {
            let value = x87_quiet(e.mem.f32(vector.addr() + offset));
            e.mem.set_f32(task.addr() + 8 + offset, value);
        }
    });
}

// Typed from 0087b760
pub fn task_queue_interface_queue_add_ripple(
    e: &mut Engine,
    this: Ptr<TaskQueueInterface>,
    value: f32,
    vector: Ptr,
) {
    with_task(e, this, 0x25, |e, task| {
        e.mem.set_u32(task.addr() + 4, x87_quiet(value).to_bits());
        for offset in [0, 4, 8] {
            let value = x87_quiet(e.mem.f32(vector.addr() + offset));
            e.mem.set_f32(task.addr() + 8 + offset, value);
        }
    });
}

// Typed from 0087b8d0
pub fn fn_0087b8d0(e: &mut Engine, first: Ptr, second: Ptr) {
    let storage = e
        .call(0x0040_1000, &args![0x10u32])
        .ptr::<TaskQueueInterface>();
    let queue = if storage.is_null() {
        storage
    } else {
        engine_core::abi::RetVal::into_ret(typed_call!(
            crate::task_queue::FAMILY,
            0x0087_a670,
            crate::task_queue::interface::fn_0087a670(
                e,
                crate::word_as(storage),
                crate::word_as(first),
                crate::word_as(second)
            )
        ))
        .ptr::<TaskQueueInterface>()
    };
    e.set_global(0x011df1a8, queue.addr());
}

// Typed from 0087b950
/// Destroys the global queue interface when present, then clears it.
pub fn fn_0087b950(e: &mut Engine) {
    let queue = e.global::<u32>(0x011df1a8);
    if queue != 0 {
        typed_call!(
            crate::interface::FAMILY,
            0x007b_3fa0,
            crate::interface::methods::trivial_deleting_destructor(e, crate::word_as(queue), 1u32)
        );
    }
    e.set_global(0x011df1a8, 0u32);
}

// Typed from 0087ce70
/// Returns the global reference collection address.
pub fn fn_0087ce70(e: &mut Engine) -> Ptr {
    let _ = e;
    Ptr::new(0x011c_4104)
}

// Typed from 0087ce80
/// Writes the PC member at +0x40.
pub fn fn_0087ce80(e: &mut Engine, object: Ptr, value: u32) {
    e.mem.set_u32(object.addr().wrapping_add(0x40), value);
}

// Typed from 0087cf10
/// Initializes a four-word parallel-array task descriptor.
pub fn fn_0087cf10(e: &mut Engine, this: Ptr, callback: u32, context: u32, count: u32) -> Ptr {
    e.mem.set_u32(this.addr(), callback);
    e.mem.set_u32(this.addr() + 4, context);
    e.mem.set_u32(this.addr() + 8, count);
    e.mem.set_u32(this.addr() + 12, 0);
    this
}

// Typed from 0087ce50
/// Returns the world-bound value through the original ST0 result.
pub fn fn_0087ce50(e: &mut Engine, object: Ptr) -> f64 {
    let bound = typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, object));
    typed_call!(
        crate::scripts::FAMILY,
        0x0084_d030,
        crate::scripts::run::float_at_c(e, crate::word_as(bound))
    )
}

// Typed from 0087cea0
pub fn fn_0087cea0(e: &mut Engine, object: Ptr) {
    if engine_core::abi::RetVal::into_ret(typed_call!(
        crate::dispatch::FAMILY,
        0x0040_19a0,
        crate::dispatch::refs::decrement(e, crate::word_as(object.addr().wrapping_add(0x60)))
    ))
    .u32()
        == 0
    {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(object))
        );
    }
}

// Typed from 0087cee0
/// Tests the bit-mask helper on the PC member at +0x410.
pub fn fn_0087cee0(e: &mut Engine, object: Ptr) -> bool {
    typed_call!(
        crate::havok::FAMILY,
        0x0062_1270,
        crate::havok::bodies::flags_masked(
            e,
            crate::word_as(object.addr().wrapping_add(0x410)),
            0x80u32
        )
    ) != 0
}

// Typed from 00c44d90
/// Each runner claims one index at a time. The callback may replace the work or shrink it.
pub fn split_task(e: &mut Engine, work: Ptr) {
    let base = work.addr();
    let mut index = 0;
    while index < e.mem.u32(base + 8) {
        index = e
            .call(0x00fd_f1c0, &args![base + 0xc])
            .u32()
            .wrapping_sub(1);
        if index < e.mem.u32(base + 8) {
            let data = e.mem.u32(base + 4);
            let callback = e.mem.u32(base);
            e.call(callback, &args![data, index]);
        }
    }
}

// Typed from 0087cfb0
pub fn actor_havok_sync_parallel_array_task_func(e: &mut Engine, array: Ptr, index: u32) {
    let entry = typed_call!(
        crate::main_unit::FAMILY,
        0x0084_4160,
        crate::main_unit::lifecycle::bgsreconstructformsinallfilesmap_query_array_element(
            e,
            crate::word_as(array),
            crate::word_as(index)
        )
    );
    let actor = e.mem.u32(entry);
    if actor == 0 || e.mem.u32(actor + 0xac) == 0 {
        return;
    }
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_2490,
        crate::cell_refs::fields::tesobjectcell_read_u8_at_41(
            e,
            crate::word_as(e.mem.u32(actor + 0xac))
        )
    ) == 0
    {
        return;
    }
    if { let parameters = engine_core::args![e.mem.u32(entry + 4)]; engine_core::typed_call!(crate::cell_refs::FAMILY, 0x00552470, crate::cell_refs::cell_state::has_cell_world_flag(e, crate::word_as(parameters[0])); registers parameters[0]) }.u8() != 0 {
        return;
    }
    if u8::from(typed_call!(
        crate::ai::FAMILY,
        0x0093_3840,
        crate::ai::mobile_object::in_dialogue_with_player(e, crate::word_as(e.mem.u32(entry)))
    )) != 0
    {
        return;
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c6_c3d0,
        crate::havok::world_shapes::bhk_ni_collision_object_synchronize(
            e,
            crate::word_as(e.mem.u32(entry + 4)),
            crate::word_as(2u32)
        )
    );
}

// Typed from 0087d030
pub fn fn_0087d030(e: &mut Engine, output: Ptr) {
    let count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, 0x011df1c4u32));
    e.with_stack(8, |e, temporaries| {
        for index in 0..count {
            let entry = typed_call!(
                crate::pathing::FAMILY,
                0x006a_7ad0,
                crate::pathing::search::element(
                    e,
                    engine_core::Ptr::new(0x011df1c4),
                    crate::word_as(index)
                )
            );
            let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, entry));
            let children = u32::from(typed_call!(
                crate::dispatch::FAMILY,
                0x0043_b480,
                crate::dispatch::scene::child_count(e, crate::word_as(node))
            ));
            if children <= 10 {
                let temporary = temporaries.addr();
                typed_call!(
                    crate::animation::FAMILY,
                    0x0063_3c90,
                    crate::animation::queued::pointer_init(
                        e,
                        crate::word_as(temporary),
                        crate::word_as(node)
                    )
                );
                typed_call!(
                    crate::pathing::FAMILY,
                    0x006c_61b0,
                    crate::pathing::ni_pointer_map::array_add(
                        e,
                        crate::word_as(output),
                        crate::word_as(temporary)
                    )
                );
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0045_cec0,
                    crate::dispatch::refs::release_held(e, crate::word_as(temporary))
                );
            } else {
                for child_index in 0..children {
                    let child = typed_call!(
                        crate::dispatch::FAMILY,
                        0x0043_b4a0,
                        crate::dispatch::scene::child(
                            e,
                            crate::word_as(node),
                            crate::word_as(child_index)
                        )
                    )
                    .addr();
                    if child != 0 {
                        let temporary = temporaries.addr() + 4;
                        typed_call!(
                            crate::animation::FAMILY,
                            0x0063_3c90,
                            crate::animation::queued::pointer_init(
                                e,
                                crate::word_as(temporary),
                                crate::word_as(child)
                            )
                        );
                        typed_call!(
                            crate::pathing::FAMILY,
                            0x006c_61b0,
                            crate::pathing::ni_pointer_map::array_add(
                                e,
                                crate::word_as(output),
                                crate::word_as(temporary)
                            )
                        );
                        typed_call!(
                            crate::dispatch::FAMILY,
                            0x0045_cec0,
                            crate::dispatch::refs::release_held(e, crate::word_as(temporary))
                        );
                    }
                }
            }
        }
    });
    typed_call!(crate::magic::FAMILY, 0x006c_6200, crate::magic::methods::magicshaderhiteffect_update_array_destruct_items(e, engine_core::Ptr::new(0x011df1c4), 0u8); words 0x011df1c4u32, 0u32);
}

/// The family's functions in this file, by exe address.
pub fn funcs() -> Vec<(u32, engine_core::AbiFn)> {
    vec![
        entry!(
            0x0087_a670,
            fn_0087a670(Ptr<TaskQueueInterface>, Ptr, Ptr) -> Ptr<TaskQueueInterface>
        ),
        entry!(0x0087_a890, fn_0087a890(Ptr, u32) -> u8),
        entry!(0x0087_d160, queue_if_active(Ptr<TaskQueueInterface>, Ptr)),
        entry!(
            0x0087_aa40,
            task_queue_interface_queue_weapon_fire(Ptr<TaskQueueInterface>, u32, u32)
        ),
        entry!(0x0087_aa90, fn_0087aa90(Ptr<TaskQueueInterface>)),
        entry!(0x0087_ab50, fn_0087ab50(Ptr<TaskQueueInterface>, u32, u32)),
        entry!(0x0087_b2b0, fn_0087b2b0(Ptr<TaskQueueInterface>, Ptr)),
        entry!(0x0087_b650, fn_0087b650(Ptr<TaskQueueInterface>, u32, Ptr)),
        entry!(0x0087_b700, fn_0087b700(Ptr<TaskQueueInterface>, f32, Ptr)),
        entry!(
            0x0087_b760,
            task_queue_interface_queue_add_ripple(Ptr<TaskQueueInterface>, f32, Ptr)
        ),
        entry!(0x0087_b8d0, fn_0087b8d0(Ptr, Ptr)),
        entry!(0x0087_b950, fn_0087b950()),
        entry!(
            0x0087_cfb0,
            actor_havok_sync_parallel_array_task_func(Ptr, u32)
        ),
        entry!(0x00c4_4d90, split_task(Ptr)),
        entry!(0x0087_d030, fn_0087d030(Ptr)),
        entry!(0x0087_ce50, fn_0087ce50(Ptr) -> f64),
        entry!(0x0087_cea0, fn_0087cea0(Ptr)),
        entry!(0x0087_cee0, fn_0087cee0(Ptr) -> bool),
        entry!(0x0087_ce70, fn_0087ce70() -> Ptr),
        entry!(0x0087_ce80, fn_0087ce80(Ptr, u32)),
        entry!(0x0087_cf10, fn_0087cf10(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x0087_ada0, fn_0087ada0(Ptr<TaskQueueInterface>, u32, Ptr)),
        entry!(0x0087_adf0, fn_0087adf0(Ptr)),
        entry!(0x0087_ae60, fn_0087ae60(Ptr<TaskQueueInterface>, Ptr)),
        entry!(0x0087_aec0, fn_0087aec0(Ptr<TaskQueueInterface>, Ptr)),
        entry!(0x0087_b0f0, fn_0087b0f0(Ptr<TaskQueueInterface>, Ptr)),
        entry!(
            0x0087_b140,
            task_queue_interface_queue_havok_remove(Ptr<TaskQueueInterface>, Ptr)
        ),
        entry!(0x0087_b190, fn_0087b190(Ptr<TaskQueueInterface>, Ptr)),
        entry!(
            0x0087_b1e0,
            task_queue_interface_queue_havok_motion_change(Ptr<TaskQueueInterface>, Ptr, u32)
        ),
        entry!(0x0087_b230, fn_0087b230(Ptr<TaskQueueInterface>, u32)),
        entry!(0x0087_b270, fn_0087b270(Ptr<TaskQueueInterface>, u32)),
        entry!(
            0x0087_b300,
            task_queue_interface_queue_havok_adjust_force_add_count(
                Ptr<TaskQueueInterface>,
                Ptr,
                u8,
                u8,
                u8,
            )
        ),
        entry!(
            0x0087_b360,
            task_queue_interface_queue_attach_weapon(Ptr<TaskQueueInterface>, u32, u32)
        ),
        entry!(0x0087_b3b0, fn_0087b3b0(Ptr<TaskQueueInterface>, u32, u32)),
        entry!(
            0x0087_b400,
            task_queue_interface_queue_set_3d_null(Ptr<TaskQueueInterface>, u32)
        ),
        entry!(
            0x0087_b440,
            task_queue_interface_queue_dismember_limb(
                Ptr<TaskQueueInterface>,
                u32,
                u32,
                u32,
                u8,
                u8,
            )
        ),
        entry!(
            0x0087_b4a0,
            fn_0087b4a0(Ptr<TaskQueueInterface>, u32, u32, f32)
        ),
        entry!(
            0x0087_b4f0,
            fn_0087b4f0(Ptr<TaskQueueInterface>, u32, u32, f32)
        ),
        entry!(0x0087_b540, fn_0087b540(Ptr<TaskQueueInterface>, u32)),
        entry!(0x0087_b580, fn_0087b580(Ptr<TaskQueueInterface>, u32)),
        entry!(
            0x0087_b5c0,
            task_queue_interface_queue_character_reset_3d(Ptr<TaskQueueInterface>, u32)
        ),
        entry!(
            0x0087_b600,
            task_queue_interface_queue_set_open_state(Ptr<TaskQueueInterface>, u32, u8, u8)
        ),
        entry!(
            0x0087_b6b0,
            task_queue_interface_queue_actor_set_havok_weapon(Ptr<TaskQueueInterface>, u32, u8)
        ),
        entry!(
            0x0087_b7c0,
            task_queue_interface_queue_actor_trigger_pain(Ptr<TaskQueueInterface>, u32, u8, u8)
        ),
        entry!(
            0x0087_b810,
            task_queue_interface_queue_actor_apply_critical_stage(Ptr<TaskQueueInterface>, u32)
        ),
        entry!(
            0x0087_b850,
            task_queue_interface_queue_actor_reset_loaded_anims(Ptr<TaskQueueInterface>, u32)
        ),
        entry!(
            0x0087_b890,
            task_queue_interface_queue_delete_active_effect(Ptr<TaskQueueInterface>, u32)
        ),
        entry!(
            0x0087_ac00,
            task_queue_interface_queue_node_attach(Ptr<TaskQueueInterface>, Ptr, Ptr, u8, u8)
        ),
        entry!(0x0087_ac60, fn_0087ac60(Ptr<TaskQueueInterface>, Ptr)),
        entry!(0x0087_acb0, fn_0087acb0(Ptr<TaskQueueInterface>, Ptr)),
        entry!(0x0087_ad00, fn_0087ad00(Ptr<TaskQueueInterface>, Ptr, u32)),
        entry!(0x0087_ad50, fn_0087ad50(Ptr<TaskQueueInterface>, Ptr)),
        entry!(0x0087_ae10, fn_0087ae10(Ptr<TaskQueueInterface>, u32, Ptr)),
        entry!(
            0x0087_af50,
            fn_0087af50(Ptr<TaskQueueInterface>, Ptr, f32, u8)
        ),
        entry!(0x0087_afa0, fn_0087afa0(Ptr<TaskQueueInterface>, Ptr, u8)),
        entry!(
            0x0087_aff0,
            task_queue_interface_queue_actor_kill(Ptr<TaskQueueInterface>, Ptr, Ptr, u32)
        ),
        entry!(
            0x0087_b040,
            fn_0087b040(Ptr<TaskQueueInterface>, Ptr, u8, u8)
        ),
        entry!(
            0x0087_b090,
            task_queue_interface_queue_actor_knock_explosion(
                Ptr<TaskQueueInterface>,
                Ptr,
                f32,
                f32,
                f32,
                f32,
            )
        ),
    ]
}
