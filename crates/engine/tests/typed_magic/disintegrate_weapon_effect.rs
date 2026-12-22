//! The disintegrate weapon effect (`magic::disintegrate_weapon_effect`) against its translation.
//!
//! What stands in: the allocator, the constructor, the target lookup, the magnitude, the message
//! and the actor's vtable slots. The copy reaches the base copy natively, so its test names the
//! magic family; the start reaches the leaf family's `008d8520`, so its test names the leaves.

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::magic::{self, disintegrate_weapon_effect as effect};

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn ok(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

/// An object whose vtable maps the given slots (byte offset, target's answer).
fn object(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
    let vtable = e.mem.alloc(0x600);
    for (offset, value) in slots {
        let value = *value;
        e.mem.set_u32(vtable + offset, vtable + offset);
        e.register_double(vtable + offset, move |_, _| ret(value));
    }
    let this = e.mem.alloc(0x100);
    e.mem.set_u32(this, vtable);
    this
}

#[test]
fn copy_constructs_and_copies_through_active_effect() {
    Diff::new(entry!(
        0x0080_d710,
        effect::disintegrate_weapon_effect_copy(Ptr) -> u32
    ))
    .family(&magic::MAGIC)
    .goes_by_address(&[0x0040_1000])
    .goes_by_address(&[0x0041_a250, 0x0068_15c0, 0x0082_56d0])
    .goes_by_address(&[0x0040_3e60])
    .inputs(&[Input::Flag])
    .expect_stops(|case| case.word(0) == 0)
    .setup(|e, case| {
        let this = e.mem.alloc(0x48);

        e.mem.set_u32(this + 0x28, 0x28);
        let made = case.word(0) != 0;
        let block = e.mem.alloc(0x48);
        e.register_double(0x0040_1000, move |_, _| ret(if made { block } else { 0 }));
        super::active_effect_lifetime::copy_source(e, this);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn start_damages_the_held_weapon_and_reports_it() {
    Diff::new(entry!(
        0x0080_d7b0,
        effect::disintegrate_weapon_effect_start(Ptr)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .family(&leaf::LEAVES)
    .family(&engine_typed::animation::ANIMATION)
    .goes_by_address(&[0x0082_2b40])
    .goes_by_address(&[0x005b_6f70])
    .goes_by_address(&[0x004b_e2d0])
    .control_words(&super::ROUNDING_BY_THREAD)
    .inputs(&[Input::Flag, Input::Flag, Input::Flag, Input::F32])
    .max_cases(64)
    .setup(|e, case| {
        let has_actor = case.word(0) != 0;
        let has_weapon = case.word(1) != 0;
        let test = case.word(2) != 0;
        let magnitude = case.f32(3);
        let actor = object(e, &[(0x3c8, 0)]);
        let holder = object(e, &[(0x148, if has_weapon { 0x4800 } else { 0 })]);
        e.mem.set_u32(actor + 0x68, holder);
        e.register_double(0x0059_bb30, move |_, _| {
            ret(if has_actor { 0x7000 } else { 0 })
        });
        e.register_double(0x0082_2b40, move |_, _| ret(actor));
        e.register_double(0x005b_6f70, move |_, _| u8::from(test).into_ret());
        e.register(0x004b_e2d0, |_, _| ret(0x6100));
        e.register(0x0055_d520, |_, _| ret(0x6200));
        e.register(0x0070_3c00, ok);
        vec![super::effect_with_magnitude(e, 0x48, magnitude)]
    })
    .goes_by_address(&[0x0055_d520])
    .run()
    .assert_same();
}
