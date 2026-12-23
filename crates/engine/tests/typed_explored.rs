//! Differential tests of native functions in worlds made up as their translations ask for them (`explore`): one test a
//! function, stated as a row of what it takes. The callees that call others or loop answer made-up words; the short
//! ones run as themselves, native on the native side. A function whose branches a made-up world doesn't reach has a
//! case of its own beside its family's other tests.

use engine as _;
use engine_core::typed::diff::Diff;
use engine_core::typed::leaf::LEAVES;
use engine_core::typed::shared::SHARED;
use engine_typed::FAMILIES;
use explore::{Explore, Worlds};

mod explore;

/// `name: address, [arguments], floats: whether it computes with them, answers: [callees], data: [(address, word)];`, and
/// after the data `, fills: [(callee, argument, offset, bytes)]` where a made-up callee has to write what the function reads, and
/// `, words: [what it compares with], seeds: [the worlds that reach its branches]` where the first worlds that work leave
/// branches out.
macro_rules! worlds {
    ($($name:ident: $addr:literal, [$($arg:expr),*], floats: $floats:literal $(, varied: $varied:literal)?,
        answers: [$($answer:literal),*],
        data: [$($data:expr),*]
        $(, fills: [$($fill:expr),*])?
        $(, words: [$($word:literal),*], seeds: [$($seed:literal),*])?;)*) => {$(
        #[test]
        fn $name() {
            super::check($addr, super::explore::Worlds {
                args: &[$($arg),*],
                answers: &[$($answer),*],
                data: &[$($data),*],
                fills: &[$($($fill),*)?],
                words: &[$($($word),*)?],
                seeds: super::SEEDS,
                chosen: &[$($($seed),*)?],
                floats: $floats,
                varied: 0 $(+ $varied)?,
            });
        }
    )*};
}
#[path = "typed_explored/ai.rs"]
mod ai;
#[path = "typed_explored/audio.rs"]
mod audio;
#[path = "typed_explored/cell_refs.rs"]
mod cell_refs;
#[path = "typed_explored/forms.rs"]
mod forms;
#[path = "typed_explored/interface.rs"]
mod interface;
#[path = "typed_explored/magic.rs"]
mod magic;
#[path = "typed_explored/pathing.rs"]
mod pathing;
#[path = "typed_explored/scripts.rs"]
mod scripts;
#[path = "typed_explored/wrapped.rs"]
mod wrapped;

const SEEDS: u32 = 48;

fn check(addr: u32, said: Worlds) {
    let native = FAMILIES
        .iter()
        .flat_map(|family| (family.funcs)())
        .find(|(at, _)| *at == addr);
    let Some(native) = native else {
        panic!("{addr:08x} has no native function")
    };
    // A made-up tree can send a function a few thousand calls deep into itself.
    let test = move || {
        FAMILIES
            .iter()
            .chain([&&LEAVES, &&SHARED])
            .fold(Diff::new(native), |diff, family| {
                diff.family_with_doubles(family)
            })
            .compares_calls_to_stand_ins()
            .explore(addr, said)
            .run()
            .assert_same();
    };
    let ran = std::thread::Builder::new()
        .stack_size(1 << 30)
        .spawn(test)
        .expect("a thread for the test")
        .join();
    if let Err(stop) = ran {
        std::panic::resume_unwind(stop);
    }
}
