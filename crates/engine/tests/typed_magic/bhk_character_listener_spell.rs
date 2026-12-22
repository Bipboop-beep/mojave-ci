//! The character listener spell (`magic::bhk_character_listener_spell`) against its translation.
//!
//! What stands in: the Havok character proxy and its thunk and velocity read, the static zero
//! vector, the entry objects, the model-loader helpers and the player. The listener reaches
//! its unit's velocity function, so its tests name the magic family and let it run natively.

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::magic::{self, bhk_character_listener_spell as listener};

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn ok(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

#[test]
fn with_a_proxy_the_velocity_is_read_between_two_thunk_calls() {
    Diff::new(entry!(
        0x0080_7080,
        listener::bhk_character_proxy_get_hk_linear_velocity(Ptr) -> u32
    ))
    .goes_by_address(&[0x0045_8b20, 0x0062_0b80])
    .goes_by_address(&[0x00ca_c950])
    .goes_by_address(&[0x00ca_c950])
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let this = e.mem.alloc(0x10);
        let proxy = if case.word(0) != 0 { 0x4444 } else { 0 };
        e.register_double(0x0062_0b80, move |_, _| ret(proxy));
        e.register(0x0045_8b20, |_, _| ret(0x0126_7e30));
        e.register(0x00c8_9720, ok);
        e.register(0x00ca_c950, |_, _| ret(0x7777));
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn constant_getters_answer_without_reading_the_receiver() {
    Diff::new(entry!(0x0080_6f00, listener::fn_00806f00(Ptr) -> u32))
        .inputs(&[Input::Word])
        .max_cases(16)
        .setup(|_e, case| vec![case.word(0)])
        .run()
        .assert_same();
    Diff::new(entry!(0x0080_6f10, listener::fn_00806f10(Ptr) -> u32))
        .inputs(&[Input::Word])
        .max_cases(16)
        .setup(|_e, case| vec![case.word(0)])
        .run()
        .assert_same();
}

/// The listener's world: a table of `count` entries, entry objects whose +0x48 is the index,
/// the word test answering `tests[index]`, the kind 0x1e for an index word of 1, owners that
/// are their word + 0x100, and the player's word 0x102.
fn rig(e: &mut Engine, count: i32, tests: &'static [u32]) -> (u32, u32) {
    e.map(0x011d_e000, 0x1000);
    e.set_global(0x011d_ea3c, 0x0700_0000u32);
    let table = e.mem.alloc(0x50);
    e.mem.set_i32(table + 0x4c, count);
    let entries = e.mem.alloc(0x200);
    e.mem.set_u32(table + 0x48, entries);
    e.register_double(0x004b_59f0, move |_, a| tests[a[0] as usize].into_ret());
    e.register(0x0043_b540, |_, a| a[0].into_ret());
    e.register(0x008c_71b0, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        Ret::default()
    });
    e.register(0x0043_b4d0, |e, a| {
        (if e.mem.u32(a[0]) == 1 { 0x1eu32 } else { 0 }).into_ret()
    });
    e.register(0x0089_f4e0, |_, _| ret(0x102));
    e.register(0x0062_0b80, |_, _| ret(0));
    e.register(0x0045_8b20, |_, _| ret(0x0126_7e30));
    e.register(0x004a_3f10, ok);
    e.register(0x0055_32a0, |_, a| a[0].into_ret());
    e.register_double(0x00c7_fa90, |_, a| ret(a[0] + 1));
    e.register_double(0x0056_f930, |_, a| ret(a[0] + 0xff));
    const ENTRY_SIZE: u32 = 0x70;
    const BODY: u32 = 0x48;
    let objects = e.mem.alloc(ENTRY_SIZE * count.max(1) as u32);
    for index in 0..count.max(0) as u32 {
        e.mem.set_u32(objects + ENTRY_SIZE * index + BODY, index);
    }
    let source = e.mem.alloc(0x10);
    e.mem.set_u32(source, objects);
    (source, table)
}

#[test]
fn fn_00806f20_stores_velocity_for_untested_entries_except_kind_0x1e() {
    Diff::new(entry!(0x0080_6f20, listener::fn_00806f20(Ptr, u32, u32)))
        .family(&magic::MAGIC)
        .goes_by_address(&[
            0x0056_f930,
            0x00c7_fa90,
            0x0043_b4d0,
            0x0043_b540,
            0x0045_8b20,
            0x0062_0b80,
            0x008c_71b0,
            0x0055_32a0,
        ])
        .goes_by_address(&[0x004b_59f0])
        .setup(|e, _| {
            let (source, table) = rig(e, 3, &[0, 0, 0]);
            vec![0x1000, source, table]
        })
        .goes_by_address(&[0x004a_3f10])
        .run()
        .assert_same();
}

#[test]
fn fn_00806f20_stops_at_the_players_entry() {
    Diff::new(entry!(0x0080_6f20, listener::fn_00806f20(Ptr, u32, u32)))
        .family(&magic::MAGIC)
        .goes_by_address(&[
            0x0056_f930,
            0x00c7_fa90,
            0x0043_b4d0,
            0x0043_b540,
            0x0045_8b20,
            0x0062_0b80,
            0x0089_f4e0,
            0x008c_71b0,
            0x0055_32a0,
        ])
        .goes_by_address(&[0x004b_59f0])
        .setup(|e, _| {
            let (source, table) = rig(e, 4, &[1, 1, 1, 1]);
            vec![0x1000, source, table]
        })
        .goes_by_address(&[0x004a_3f10])
        .run()
        .assert_same();
}
