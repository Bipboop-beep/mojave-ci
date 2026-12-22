//! Differential tests of the `wrapped` family's functions whose world has to be a real one: in a made-up world
//! (`typed_explored`) they loop without an end, or miss what a callee writes through a pointer.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input, ROUNDING_BY_THREAD};
use engine_core::typed::leaf::LEAVES;
use engine_core::typed::shared::SHARED;
use engine_typed::wrapped::calendar;
use engine_typed::FAMILIES;

const WORLD: u32 = 0x0600_0000;
const PAGE: u32 = 0x1000;

/// The calendar's six globals, 0x40 bytes each, in the order of its fields: year, month, day, hour, days passed and
/// time scale.
const GLOBALS: u32 = WORLD + 0x100;
const GLOBAL_VALUE: u32 = 0x24;
const DAYS_IN_MONTH: u32 = 0x0118_8ecc;
const LAST_HOUR: u32 = 0x011d_e7e4;
const LAST_HOUR_SET: u32 = 0x011d_e7e8;

fn floats<const N: usize>(values: [f32; N]) -> Input {
    Input::Of(Vec::leak(values.iter().map(|v| v.to_bits()).collect()))
}

/// The comparison of the function at `addr`, with every native version beside it.
fn native(addr: u32) -> (u32, AbiFn) {
    FAMILIES
        .iter()
        .flat_map(|family| (family.funcs)())
        .find(|(at, _)| *at == addr)
        .expect("the function has a native version")
}

trait Beside {
    /// With every native version beside the function.
    fn beside_every_family(self) -> Self;
}

impl Beside for Diff {
    fn beside_every_family(self) -> Self {
        FAMILIES
            .iter()
            .chain([&&LEAVES, &&SHARED])
            .fold(self, |diff, family| diff.family_with_doubles(family))
            .compares_calls_to_stand_ins()
    }
}

#[test]
fn calendar_passes_time() {
    Diff::new(entry!(
        0x0086_7a40,
        calendar::fn_00867a40(Ptr<calendar::Calendar>, f32)
    ))
    .beside_every_family()
    .control_words(&ROUNDING_BY_THREAD)
    .max_cases(300)
    .inputs(&[
        // Seconds: at the time scale below, minutes, more than one day, several days, and values that quiet.
        floats([0.137, 1900.3, 7100.7, f32::NAN, f32::from_bits(0x7fa0_1234)]),
        // The hour: with and without midnight passed, 24 itself, and one that goes back.
        floats([0.0, 13.37, 23.999_998, 24.0, 47.13, -3.3]),
        // The day and the month, up to the last ones of a month and of the year (months count from 0).
        floats([1.0, 27.9, 28.0, 30.1, 31.0]),
        floats([0.0, 1.0, 10.7, 11.0, 12.0]),
        floats([30.0, 113.7]),
        // Whether the last hour was set, and the hour it was.
        Input::Flag,
        floats([0.0, 12.9, 13.1, 200.0]),
        // The calendar's own flag for the days passed.
        Input::Flag,
    ])
    .setup(|e, case| {
        for page in [WORLD, 0x0101_2000, 0x0103_5000, 0x0118_8000, 0x011d_e000] {
            e.map(page, PAGE);
        }
        e.mem.set_f64(0x0101_2070, 1.0);
        e.mem.set_f64(0x0101_2640, 3600.0);
        e.mem.set_f64(0x0103_56d8, 24.0);
        e.mem.set_f64(0x0103_5710, 12.0);
        let days: [u16; 12] = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
        for (at, days) in (DAYS_IN_MONTH..).step_by(2).zip(days) {
            e.mem.set_u16(at, days);
        }
        let values = [
            2281.0f32.to_bits(),
            case.word(3),
            case.word(2),
            case.word(1),
            77.31f32.to_bits(),
            case.word(4),
        ];
        for (n, value) in (0..).zip(values) {
            let global = GLOBALS + 0x40 * n;
            e.mem.set_u32(WORLD + 4 * n, global);
            e.mem.set_u32(global + GLOBAL_VALUE, value);
        }
        e.mem.set_u32(WORLD + 0x18, 0x6b6b_6b6b);
        e.mem.set_u8(WORLD + 0x1c, u8::from(case.word(7) != 0));
        e.mem.set_u32(LAST_HOUR_SET, 0x6b6b_6b6a | case.word(5));
        e.mem.set_u32(LAST_HOUR, case.word(6));
        vec![WORLD, case.word(0)]
    })
    .run()
    .assert_same();
}

/// The C runtime's `fopen_s` leaves the handle in its first argument, or 0 when the file does not open.
#[test]
fn file_opens_in_the_mode_it_was_made_for() {
    const OPEN: u32 = 0x00ec_9a5e;
    const CLOSE: u32 = 0x00ec_9907;
    const READ_SIZE: u32 = 0x00af_f490;
    Diff::new(native(0x00af_f300))
        .beside_every_family()
        .inputs(&[
            // For reading, for appending, and any other kind.
            Input::Of(&[0, 1, 2]),
            // Text or binary: the function looks at the low byte only.
            Input::Of(&[0, 1, 0x6b00]),
            // Which of up to three tries open, a bit each.
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]),
            // The handle the file already has.
            Input::Of(&[0, 0x0077_1130]),
            Input::Flag,
        ])
        .setup(|e, case| {
            e.map(WORLD, PAGE);
            e.mem.write(WORLD, &[0x6b; 0x200]);
            e.mem.set_u32(WORLD + 0x24, case.word(3));
            e.mem.set_u32(WORLD + 0x28, case.word(0));
            e.mem.set_u8(WORLD + 0x2c, u8::from(case.word(4) != 0));
            let opens = case.word(2);
            let tries = std::cell::Cell::new(0);
            e.register_double(OPEN, move |e, args| {
                let n = tries.replace(tries.get() + 1);
                let handle = if opens >> n & 1 == 0 {
                    0
                } else {
                    0x0077_2000 + n
                };
                e.mem.set_u32(args[0], handle);
                0u32.into_ret()
            });
            e.register_double(CLOSE, |_, _| 0u32.into_ret());
            // `00aff490` marks the file good when it has a handle, else bad.
            e.register_double(READ_SIZE, |e, args| {
                let good = e.mem.u32(args[0] + 0x24) != 0;
                e.mem.set_u8(args[0] + 0x2c, u8::from(good));
                0u32.into_ret()
            });
            vec![WORLD, 0x6b6b_6b6b, case.word(1)]
        })
        .run()
        .assert_same();
}

/// A line of up to 0x1ff bytes is kept, a longer one is an error of the script, and a comment does not count.
#[test]
fn script_line_is_too_long() {
    const LINE: u32 = WORLD + 0x1000;
    const TEXT: u32 = WORLD + 0x2000;
    const REPORT: u32 = 0x005a_ea90;
    const ISALNUM: u32 = 0x00ec_89e9;
    Diff::new(native(0x005a_f3f0))
        .beside_every_family()
        .inputs(&[
            Input::Of(&[0x1fd, 0x1fe, 0x1ff, 0x200, 0x233]),
            // What the line starts with: a letter, blanks, or a quote.
            Input::Of(&[0x6162, 0x2009, 0x2241]),
            // What follows it: the end of the text, a line end, or a comment.
            Input::Of(&[0, 0x0a0d, 0x0a78_3b20]),
        ])
        .setup(|e, case| {
            e.map(WORLD, 4 * PAGE);
            e.mem.write(LINE, &[0x6b; 0x420]);
            e.mem.set_u32(LINE + 0x204, 0);
            let mut text = vec![b'x'; case.word(0) as usize];
            text[..2].copy_from_slice(&(case.word(1) as u16).to_be_bytes());
            text.extend(case.word(2).to_le_bytes());
            text.push(0);
            e.mem.write(TEXT, &text);
            e.mem.set_u32(WORLD, TEXT - 0x10);
            e.mem.set_u32(WORLD + 4, 0x10);
            e.register_double(REPORT, |_, _| 0u32.into_ret());
            e.register_double(ISALNUM, |_, args| {
                (u32::from((args[0] as u8).is_ascii_alphanumeric()) * 0x102).into_ret()
            });
            vec![WORLD, LINE]
        })
        .run()
        .assert_same();
}

const TASKS: u32 = WORLD + 0x100;
const TASK_VTABLE: u32 = WORLD + 0x200;
const TASK_FINISH: u32 = 0x0077_1010;
const TASK_SET_PRIORITY: u32 = 0x0077_1020;
const TASK_RELEASE: u32 = 0x0044_dd60;
const REFERENCES: u32 = WORLD + 0x300;
const CELL: u32 = WORLD + 0x600;
const MAP: u32 = WORLD + 0x800;

/// A task map of `count` entries whose walk `iterate` hands out one entry each time, then marks the iterator's end.
fn task_map(e: &mut Engine, iterate: u32, count: u32) {
    e.map(WORLD, PAGE);
    e.mem.write(WORLD, &[0x6b; 0x1000]);
    e.mem.set_u32(WORLD + 8, MAP);
    e.mem.set_u32(WORLD + 0xc, MAP);
    e.mem.set_u32(TASK_VTABLE + 0x1c, TASK_SET_PRIORITY);
    e.mem.set_u32(TASK_VTABLE + 0x20, TASK_FINISH);
    for n in 0..count {
        e.mem.set_u32(TASKS + 0x40 * n, TASK_VTABLE);
    }
    for at in [TASK_FINISH, TASK_SET_PRIORITY, TASK_RELEASE] {
        e.register_double(at, |_, _| 0x6b6b_6b6bu32.into_ret());
    }
    let next = std::cell::Cell::new(0);
    e.register_double(iterate, move |e, args| {
        let n = next.replace(next.get() + 1);
        assert_eq!(args[0], MAP);
        if n == count {
            e.mem.set_u8(args[1] + 0xc, 2);
            return 0u32.into_ret();
        }
        e.mem.set_u32(args[2], REFERENCES + 0x80 * n);
        e.mem.set_u32(args[3], TASKS + 0x40 * n);
        1u32.into_ret()
    });
}

/// Each task of the map gets its cell's priority when it has another one.
#[test]
fn queued_references_get_their_cells_priority() {
    Diff::new(native(0x0044_6b50))
        .beside_every_family()
        .inputs(&[
            Input::Of(&[0, 1, 2, 3]),
            // The cells of the entries: none, the function's own, or another one.
            Input::Of(&[0, CELL, CELL + 0x40]),
            Input::Of(&[0, CELL, CELL + 0x40]),
            // Whether the 3D is critical, a bit for each entry.
            Input::Of(&[0, 1, 2, 3]),
            // The priority of the cell and the ones the tasks have.
            Input::Of(&[0, 3, 5]),
            Input::Of(&[0, 3]),
        ])
        .setup(|e, case| {
            let (count, critical) = (case.word(0), case.word(3));
            let (wanted, current) = (case.word(4), case.word(5));
            task_map(e, 0x0090_6570, count);
            e.map(0x011d_e000, PAGE);
            e.mem.set_u32(0x011d_ea10, WORLD + 0xc00);
            for (n, cell) in [case.word(1), case.word(2), CELL].into_iter().enumerate() {
                e.mem.set_u32(REFERENCES + 0x80 * n as u32 + 0x40, cell);
            }
            e.register_double(0x0043_cc60, move |_, args| {
                (current + (args[0] - TASKS) / 0x40).into_ret()
            });
            e.register_double(0x0057_2350, move |_, args| {
                (critical >> ((args[0] - REFERENCES) / 0x80) & 1).into_ret()
            });
            e.register_double(0x0045_8be0, move |_, _| wanted.into_ret());
            vec![WORLD, CELL]
        })
        .run()
        .assert_same();
}

/// The queued models are finished until the map ends (true) or the time is up (false).
#[test]
fn queued_models_are_finished_until_the_time_is_up() {
    Diff::new(native(0x0044_8cc0))
        .beside_every_family()
        .inputs(&[
            Input::Of(&[0, 1, 2, 3]),
            // How many entries the time is enough for.
            Input::Of(&[0, 1, 2, 3, 9]),
            // The task manager's mode: in play (6) the time is short.
            Input::Of(&[0, 5, 6]),
        ])
        .setup(|e, case| {
            let (count, enough) = (case.word(0), case.word(1));
            task_map(e, 0x0044_b8d0, count);
            e.map(0x0120_2000, PAGE);
            e.map(0x0101_7000, PAGE);
            e.mem.set_u32(0x0120_2d98, WORLD + 0xc00);
            e.mem.set_u32(WORLD + 0xc68, case.word(2));
            e.mem.set_f32(0x0101_712c, 5.0);
            e.mem.set_f32(0x0101_7130, 100_000.0);
            e.register_double(0x0044_8e30, |_, _| 0u32.into_ret());
            let asked = std::cell::Cell::new(0);
            e.register_double(0x0044_8e70, move |_, _| {
                u32::from(asked.replace(asked.get() + 1) >= enough).into_ret()
            });
            vec![WORLD]
        })
        .run()
        .assert_same();
}

/// An item without an interpolator is left at its first word: the rest of it may lie on a page that is not there.
#[test]
fn an_item_without_an_interpolator_is_not_read_on() {
    Diff::new(native(0x00a3_0900))
        .beside_every_family()
        .inputs(&[Input::Of(&[1, 2, 3])])
        .setup(|e, case| {
            const BLEND: u32 = WORLD + 0x200;
            const ADD_INFO: u32 = 0x0077_1010;
            let count = case.word(0);
            e.map(WORLD, PAGE);
            e.mem.write(WORLD, &[0x6b; 0x1000]);
            let items = WORLD + PAGE - 4 - 0x10 * (count - 1);
            for n in 0..count - 1 {
                e.mem.set_u32(items + 0x10 * n, WORLD + 0x100);
                e.mem.set_u32(items + 0x10 * n + 8, BLEND);
            }
            e.mem.set_u32(WORLD + PAGE - 4, 0);
            e.mem.set_u32(BLEND, WORLD + 0x300);
            e.mem.set_u32(WORLD + 0x300 + 0xdc, ADD_INFO);
            e.mem.set_u32(WORLD + 0xc, count);
            e.mem.set_u32(WORLD + 0x14, items);
            e.register_double(ADD_INFO, |_, _| 0x37u32.into_ret());
            vec![WORLD, 0x6b6b_6bfe]
        })
        .run()
        .assert_same();
}
