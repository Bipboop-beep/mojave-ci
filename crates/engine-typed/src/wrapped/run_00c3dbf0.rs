use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// Fields as the code uses them (the class is not named in the code): the
/// task queue +0x64, the mode +0x68 (6 picks the first time budget and
/// skips the priority rewrite), the callback run after each task +0x70 and
/// the callback run first +0x74. A task's 64-bit key is at +0x10.
const QUEUE: u32 = 0x64;
const MODE: u32 = 0x68;
const AFTER_TASK: u32 = 0x70;
const BEFORE_RUN: u32 = 0x74;
/// The mode with its own budget.
const MODE_SIX: u32 = 6;

/// Globals: the "running" byte, the two time budgets (the code tests the
/// constant addresses `01202da8` and `01202db4`, which are never null, and
/// then reads the words 4 bytes after them), the fallback word the
/// never-taken branches clear and read, the timer scale, and the task
/// sequence counter.
const RUNNING: u32 = 0x0120_2dd8;
const BUDGET_SIX: u32 = 0x0120_2dac;
const BUDGET_OTHER: u32 = 0x0120_2db8;
const TIMER_SCALE: u32 = 0x011a_c39c;
/// A task's virtual slots: `0x14` runs it, `0x18` prepares it.
const SLOT_TASK_RUN: u32 = 0x14;

// Typed from 00c3dbf0
/// Finishes queued tasks until the time budget is used up.
pub fn fn_00c3dbf0(e: &mut Engine, this: Ptr) -> u8 {
    let this = this.addr();
    if e.mem.u8(RUNNING) != 0 {
        return 1;
    }
    // The hitch log's timers (main only; no effect on the game).
    let _whole = engine_core::hitch::Timed::main(engine_core::hitch::Count::LoadFinishNs);
    let mut result = 1u8;
    e.mem.set_u8(RUNNING, 1);
    let budget_word = if e.mem.u32(this.wrapping_add(MODE)) == MODE_SIX {
        BUDGET_SIX
    } else {
        BUDGET_OTHER
    };
    let budget = e.mem.u32(budget_word);
    let start = typed_call!(
        crate::bs_core::FAMILY,
        0x00aa_4d80,
        crate::bs_core::bsprecisiontimer::bs_precision_timer_get_timer(e)
    );
    let ticks = x87_mul(f64::from(budget), x87_m32(e.mem.u32(TIMER_SCALE)));
    let limit = typed_call!(
        crate::crt::FAMILY,
        0x00ec_62f6,
        crate::crt::math::ftol2_x87(e, ticks)
    );
    let before = e.mem.u32(this.wrapping_add(BEFORE_RUN));
    if before != 0 {
        result = e.call(before, &args![before]).u8();
    }
    e.with_stack(4, |e, task| {
        let task = task.addr();
        e.mem.set_u32(task, 0);
        let queue = e.mem.u32(this.wrapping_add(QUEUE));
        typed_call!(
            crate::io_tasks::FAMILY,
            0x00c3_e420,
            crate::io_tasks::fn_00c3e420(e, crate::word_as(queue), crate::word_as(task))
        );
        while e.mem.u32(task) != 0 {
            let current = e.mem.u32(task);
            let timed = engine_core::hitch::Timed::main(engine_core::hitch::Count::LoadFinishNs);
            e.vcall(current, SLOT_TASK_RUN, &args![]);
            let ns = timed.ns();
            std::mem::forget(timed);
            if ns > 0 {
                engine_core::hitch::main_load_task(e.mem.u32(current), ns);
            }
            let after = e.mem.u32(this.wrapping_add(AFTER_TASK));
            if after != 0 {
                e.call(after, &args![this]);
            }
            let elapsed = typed_call!(
                crate::bs_core::FAMILY,
                0x00aa_4d80,
                crate::bs_core::bsprecisiontimer::bs_precision_timer_get_timer(e)
            )
            .wrapping_sub(start);
            if (elapsed as i64) > (limit as i64) {
                if e.mem.u32(task) != 0 {
                    let held = e.mem.u32(task);
                    if held != 0 {
                        typed_call!(
                            crate::forms::FAMILY,
                            0x0044_dd60,
                            crate::forms::queued_maps::release_task(e, crate::word_as(held))
                        );
                    }
                    e.mem.set_u32(task, 0);
                }
            } else {
                let queue = e.mem.u32(this.wrapping_add(QUEUE));
                typed_call!(
                    crate::io_tasks::FAMILY,
                    0x00c3_e420,
                    crate::io_tasks::fn_00c3e420(e, crate::word_as(queue), crate::word_as(task))
                );
            }
        }
        e.mem.set_u8(RUNNING, 0);
        let held = e.mem.u32(task);
        if held != 0 {
            typed_call!(
                crate::forms::FAMILY,
                0x0044_dd60,
                crate::forms::queued_maps::release_task(e, crate::word_as(held))
            );
        }
    });
    result
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x00c3_dbf0, fn_00c3dbf0(Ptr) -> u8)]
}
