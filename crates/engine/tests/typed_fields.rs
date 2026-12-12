//! Differential tests of single-field accessors and fixed answers.
//! The nonzero neighbours expose a store with the wrong width even for a zero value.
use engine as _;
use engine_core::typed::diff::{Diff, Input};

const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
const WORDS: &[u32] = &[
    0,
    1,
    0x8000_0000,
    0x0123_45fe,
    u32::MAX,
    0x7f80_1234,
    0xffc0_5678,
    0x3fc0_0000,
];
const GUARD: u32 = 0xb6d5_19a3;
const WORD: u32 = 4;

fn inputs(diff: Diff, float: bool) -> Diff {
    let diff = if float {
        diff.control_words(ROUNDING_BY_THREAD)
    } else {
        diff
    };
    diff.inputs(&[Input::Of(WORDS)])
}

fn arguments(count: usize, seed: u32) -> Vec<u32> {
    (0..count).map(|i| seed.rotate_left(i as u32)).collect()
}

trait FieldDiff {
    fn with_values(self, argc: usize, float: bool) -> Self;
    fn with_global(self, argc: usize, address: u32, float: bool) -> Self;
    fn with_object(self, argc: usize, position: usize, offset: u32, float: bool) -> Self;
}

impl FieldDiff for Diff {
    fn with_values(self, argc: usize, float: bool) -> Self {
        inputs(self, float).setup(move |_, c| arguments(argc, c.word(0)))
    }

    fn with_global(self, argc: usize, address: u32, float: bool) -> Self {
        inputs(self, float).setup(move |e, c| {
            e.map(address - WORD, 3 * WORD);
            e.mem.set_u32(address - WORD, GUARD);
            e.mem
                .set_u32(address, if argc == 0 { c.word(0) } else { !c.word(0) });
            e.mem.set_u32(address + WORD, !GUARD);
            arguments(argc, c.word(0))
        })
    }

    fn with_object(self, argc: usize, position: usize, offset: u32, float: bool) -> Self {
        inputs(self, float).setup(move |e, c| {
            let object = e.mem.alloc(offset + 3 * WORD) + WORD;
            let at = object + offset;
            e.mem.set_u32(at - WORD, GUARD);
            e.mem
                .set_u32(at, if argc == 1 { c.word(0) } else { !c.word(0) });
            e.mem.set_u32(at + WORD, !GUARD);
            let mut args = arguments(argc, c.word(0));
            if argc == 2 {
                args[1 - position] = c.word(0);
            }
            args[position] = object;
            args
        })
    }
}

#[path = "typed_fields/ai.rs"]
mod ai;
#[path = "typed_fields/cell_refs.rs"]
mod cell_refs;
#[path = "typed_fields/forms.rs"]
mod forms;
#[path = "typed_fields/havok.rs"]
mod havok;
#[path = "typed_fields/interface.rs"]
mod interface;
#[path = "typed_fields/magic.rs"]
mod magic;
#[path = "typed_fields/misc.rs"]
mod misc;
#[path = "typed_fields/records_ai.rs"]
mod records_ai;
#[path = "typed_fields/records_cell_refs.rs"]
mod records_cell_refs;
#[path = "typed_fields/records_forms.rs"]
mod records_forms;
#[path = "typed_fields/records_havok.rs"]
mod records_havok;
#[path = "typed_fields/records_interface.rs"]
mod records_interface;
#[path = "typed_fields/records_magic.rs"]
mod records_magic;
#[path = "typed_fields/records_main.rs"]
mod records_main;
#[path = "typed_fields/scripts.rs"]
mod scripts;
#[path = "typed_fields/wrapped.rs"]
mod wrapped;
