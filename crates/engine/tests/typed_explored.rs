//! Differential tests of native functions in worlds made up as their translations ask for them (`explore`): one test a
//! function, stated as a row of what it takes. The callees that call others or loop answer made-up words; the short
//! ones run as themselves, native on the native side. A function whose branches a made-up world doesn't reach has a
//! case of its own beside its family's other tests.

use engine as _;
use engine_core::typed::diff::Diff;
use engine_typed::FAMILIES;
use explore::{Explore, Worlds};

mod explore;

/// `name: address, [arguments], floats: whether it computes with them, answers: [callees], data: [(address, word)];`
macro_rules! worlds {
    ($($name:ident: $addr:literal, [$($arg:expr),*], floats: $floats:literal,
        answers: [$($answer:literal),*],
        data: [$($data:expr),*];)*) => {$(
        #[test]
        fn $name() {
            super::check($addr, super::explore::Worlds {
                args: &[$($arg),*],
                answers: &[$($answer),*],
                data: &[$($data),*],
                seeds: super::SEEDS,
                floats: $floats,
            });
        }
    )*};
}
use worlds;
#[path = "typed_explored/ai.rs"]
mod ai;
#[path = "typed_explored/cell_refs.rs"]
mod cell_refs;
#[path = "typed_explored/forms.rs"]
mod forms;
#[path = "typed_explored/interface.rs"]
mod interface;
#[path = "typed_explored/magic.rs"]
mod magic;
#[path = "typed_explored/audio.rs"]
mod audio;
#[path = "typed_explored/pathing.rs"]
mod pathing;
#[path = "typed_explored/scripts.rs"]
mod scripts;

const SEEDS: u32 = 48;

fn check(addr: u32, said: Worlds) {
    let native = FAMILIES
        .iter()
        .flat_map(|family| (family.funcs)())
        .find(|(at, _)| *at == addr);
    let Some(native) = native else {
        panic!("{addr:08x} has no native function")
    };
    FAMILIES
        .iter()
        .fold(Diff::new(native), |diff, family| {
            diff.family_with_doubles(family)
        })
        .explore(addr, said)
        .run()
        .assert_same();
}
