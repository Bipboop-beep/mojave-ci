use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::shader::{scissor_state, SHADER};

const SLOT_SCISSOR_TEST_011FFCE8: u32 = 0x011f_fce8;

const RENDERER: u32 = 0x011f_9508;

const STATE_SETTER: u32 = 0x0066_0068;

fn engine(e: &mut Engine) -> (u32,) {
    e.map(0x011f_9000, 0x7000);
    let renderer = e.mem.alloc(0x8bc);
    let object = e.mem.alloc(0x800);
    let vtable = e.mem.alloc(0x6c);
    e.mem.set_u32(vtable + 0x68, STATE_SETTER);
    e.mem.set_u32(object, vtable);
    e.mem.set_u32(renderer + 0x8b8, object);
    e.mem.set_u32(RENDERER, renderer);
    e.register(STATE_SETTER, |_, _| Ret::default());
    (object,)
}
fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
}
#[test]
fn enable() {
    Diff::new(entry!(0x00b9_84f0, scissor_state::enable(u8, i32)))
        .with(check)
        .setup(|e, _| {
            let (_object,) = engine(e);
            e.mem.set_u32(SLOT_SCISSOR_TEST_011FFCE8, 3);
            [1, 1].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b9_84f0, scissor_state::enable(u8, i32)))
        .with(check)
        .setup(|e, _| {
            let (_object,) = engine(e);
            e.mem.set_u32(SLOT_SCISSOR_TEST_011FFCE8, 3);
            e.mem.set_u32(0x011f_f9d8 + 12, 1);
            [0, u32::MAX].to_vec()
        })
        .run()
        .assert_same();
}
