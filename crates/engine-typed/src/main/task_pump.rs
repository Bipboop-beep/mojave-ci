//! The main thread's task queues: draining one (`0087a7d0`), and the two drains of a frame, the first
//! queue (`0087a790`) and the secondary one (`0087a850`). The drains are timed for the hitch log
//! ([`engine_core::stage_time`]), which changes none of the game's calls.

use engine_core::prelude::*;
use engine_core::stage_time;
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `TaskQueueInterface` (Xbox PDB), verified by 0087a670's PC stores.
    pub struct TaskQueueInterface: 0x10 {
        0x00 pQueue: Ptr,
        0x04 pSecondaryQueue: Ptr,
        0x08 pActiveQueue: Ptr,
        0x0C iProcessingThread: u32,
    }
}

layout! {
    /// `BSPackedTaskQueue` (Xbox PDB, 0x28 bytes); the PC code reads the
    /// fields below at the same offsets.
    pub struct BSPackedTaskQueue: 0x28 {
        /// `Queue.pHead` (Xbox PDB `BSTCommonScrapHeapMessageQueue::pHead`).
        0x0C pHead: Ptr,
        /// `pUnpackFunc` (Xbox PDB): called with each popped task.
        0x20 pUnpackFunc: u32,
        /// `bProcessing` (Xbox PDB).
        0x24 bProcessing: bool,
    }
}

/// The vtable slot of `BSTMessageQueue::TryPop` (`+0x10`): pops one task
/// into the buffer passed on the stack, returns whether there was one.
const TRY_POP_SLOT: u32 = 0x10;
/// Size of the task record `BSPackedTask` the loop pops (the local buffer).
const PACKED_TASK_SIZE: u32 = 0x20;

/// Address of the `InputSources` semaphore (`+0x14`) of a queue.
fn input_sources(queue: Ptr<BSPackedTaskQueue>) -> u32 {
    queue.addr().wrapping_add(0x14)
}

// Typed from 0087a7d0
/// Drains one queue through its unpack function until it is empty and nothing is announced;
/// answers the last pop's result.
pub fn fn_0087a7d0(e: &mut Engine, this: Ptr<BSPackedTaskQueue>) -> u8 {
    drain(e, this, None)
}

/// [`fn_0087a7d0`]'s body. `timed`: main's drain in its frame tail, timed for the hitch log
/// (`engine_core::stage_time::drain`: each task's tag and time, and the turns the loop takes on an empty queue while
/// another thread's input is open); the game's calls and their order are the same either way.
fn drain(
    e: &mut Engine,
    this: Ptr<BSPackedTaskQueue>,
    timed: Option<stage_time::DrainQueue>,
) -> u8 {
    let mut timed = timed.map(stage_time::drain).filter(stage_time::Drain::on);
    e.set(this, BSPackedTaskQueue::bProcessing, true);
    let mut popped = 1;
    e.with_stack(PACKED_TASK_SIZE, |e, task| {
        while popped != 0
            || typed_call!(
                leaf::FAMILY,
                0x0055_9450,
                leaf::word_at_0(e, input_sources(this))
            )
            .into_ret()
            .i32()
                > 0
        {
            if popped == 0 {
                // The queue was empty and another thread's input is still open: the loop goes round again.
                if let Some(d) = &mut timed {
                    d.waited();
                }
            }
            popped = e.vcall(this.addr(), TRY_POP_SLOT, &args![task]).u8();
            if popped != 0 {
                let unpack = e.get(this, BSPackedTaskQueue::pUnpackFunc);
                match &mut timed {
                    Some(d) => {
                        // The record's tag (its first word) before the unpack reads it.
                        let tag = e.mem.u32(task.addr());
                        let started = d.task_start();
                        e.call(unpack, &args![task]);
                        d.task_end(tag, started);
                    }
                    None => {
                        e.call(unpack, &args![task]);
                    }
                }
            }
        }
    });
    e.set(this, BSPackedTaskQueue::bProcessing, false);
    if let Some(d) = timed {
        d.end();
    }
    popped
}

// Typed from 0087a790
/// Turns the tasks to the second queue and drains the first as the processing thread.
pub fn fn_0087a790(e: &mut Engine, this: Ptr<TaskQueueInterface>) {
    let secondary = e.get(this, TaskQueueInterface::pSecondaryQueue);
    e.set(this, TaskQueueInterface::pActiveQueue, secondary);
    let thread = typed_call!(
        crate::dispatch::FAMILY,
        0x0040_fc90,
        crate::dispatch::refs::current_thread(e)
    )
    .into_ret()
    .u32();
    e.set(this, TaskQueueInterface::iProcessingThread, thread);
    let queue = e
        .get(this, TaskQueueInterface::pQueue)
        .cast::<BSPackedTaskQueue>();
    drain(e, queue, Some(stage_time::DrainQueue::First));
    e.set(this, TaskQueueInterface::iProcessingThread, 0);
}

// Typed from 0087a850
/// Drains the second queue as the processing thread and turns the tasks back to the first.
pub fn fn_0087a850(e: &mut Engine, this: Ptr<TaskQueueInterface>) {
    let thread = typed_call!(
        crate::dispatch::FAMILY,
        0x0040_fc90,
        crate::dispatch::refs::current_thread(e)
    )
    .into_ret()
    .u32();
    e.set(this, TaskQueueInterface::iProcessingThread, thread);
    let queue = e
        .get(this, TaskQueueInterface::pSecondaryQueue)
        .cast::<BSPackedTaskQueue>();
    drain(e, queue, Some(stage_time::DrainQueue::Secondary));
    e.set(this, TaskQueueInterface::iProcessingThread, 0);
    let first = e.get(this, TaskQueueInterface::pQueue);
    e.set(this, TaskQueueInterface::pActiveQueue, first);
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0087_a790, fn_0087a790(Ptr<TaskQueueInterface>)),
        entry!(0x0087_a7d0, fn_0087a7d0(Ptr<BSPackedTaskQueue>) -> u8),
        entry!(0x0087_a850, fn_0087a850(Ptr<TaskQueueInterface>)),
    ]
}
