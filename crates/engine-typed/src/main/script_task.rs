//! Queues a script command for the main thread with its parameters (`0087a8b0`, `cdecl` with variable
//! arguments).

use engine_core::prelude::*;
use engine_core::{typed_call, AbiFn};

// Typed from 0087a8b0
/// Queues a script command with its parameters packed by the command table's types: a double as a
/// float, a form as its id. Those past the eighth word are dropped.
pub fn queue_script_command(e: &mut Engine, words: &[u32]) -> Ret {
    assert!(
        words.len() >= 3,
        "0087a8b0 needs at least 3 argument words, got {}",
        words.len()
    );
    let (queue, command, reference) = (words[0], words[1], words[2]);
    let rest = &words[3..];
    let words = u32::try_from(rest.len()).expect("a few argument words");
    e.with_stack(0x20 + 4 * words + 8, |e, frame| {
        let task = frame.addr();
        let arguments = task + 0x20;
        for (index, word) in (0u32..).zip(rest) {
            e.mem.set_u32(arguments + 4 * index, *word);
        }
        e.mem.set_u32(task, 0x1f);
        e.mem.set_u32(task + 4, command);
        let id = if reference != 0 {
            typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, reference))
        } else {
            0
        };
        e.mem.set_u32(task + 8, id);
        let mut next = arguments;
        let mut slot = 3u32;
        // The table's start plus 0x10, as the immediates `0087A909` and `0087A948` give it (moved
        // by a built-in script extender, ADR-0016).
        let entry = e
            .script_tables()
            .start
            .wrapping_add(0x10)
            .wrapping_add(command.wrapping_sub(0x1000).wrapping_mul(0x28));
        let count = e.mem.u16(entry.wrapping_add(2));
        let mut index = 0i32;
        while index < i32::from(count) {
            if slot < 8 {
                let descriptors = e.mem.u32(entry.wrapping_add(4));
                let kind = e.mem.u32(
                    descriptors
                        .wrapping_add((index as u32).wrapping_mul(0xc))
                        .wrapping_add(4),
                );
                match kind.wrapping_sub(1) {
                    0 | 7 => {
                        next = next.wrapping_add(4);
                        let word = e.mem.u32(next.wrapping_sub(4));
                        e.mem.set_u32(task + 4 * slot, word);
                        slot += 1;
                    }
                    1 => {
                        next = next.wrapping_add(8);
                        let value = x87_load64(e.mem.u64(next.wrapping_sub(8)));
                        e.mem.set_u32(task + 4 * slot, x87_store32(value));
                        slot += 1;
                    }
                    3 | 5 => {
                        next = next.wrapping_add(4);
                        let form = e.mem.u32(next.wrapping_sub(4));
                        let id = if form != 0 {
                            typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form))
                        } else {
                            0
                        };
                        e.mem.set_u32(task + 4 * slot, id);
                        slot += 1;
                    }
                    // Types 3, 5 and 7, and any type past 8, take nothing.
                    _ => {}
                }
            }
            index += 1;
        }
        typed_call!(
            crate::task_queue::FAMILY,
            0x0087_d160,
            crate::task_queue::interface::queue_if_active(
                e,
                crate::word_as(queue),
                crate::word_as(task)
            )
        );
    });
    Ret::default()
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![(0x0087_a8b0, queue_script_command as AbiFn)]
}
