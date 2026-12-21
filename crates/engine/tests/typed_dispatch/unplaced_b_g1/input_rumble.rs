//! Differential tests for batch `unplaced-b-008` (28 functions: `00a259b0`..`00a26a50`).

use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_typed::dispatch::unplaced_b_g1::input_rumble;

use super::{
    alloc_sentinel, map_rdata, register_allocator_stubs, DispatchDiff, ROUNDING_BY_THREAD,
};

#[test]
fn platform_singleton_construct_diff() {
    Diff::new(entry!(
        0x00a2_59b0,
        input_rumble::platform_singleton_construct(u32) -> u32
    ))
    .dispatch()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, _| {
        let this = alloc_sentinel(e, 0x14280);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn platform_singleton_destruct_diff() {
    // A non-null global recurses before any store can clear it.
    // Exercise the terminating path with both empty and chained lists.
    Diff::new(entry!(
        0x00a2_5b00,
        input_rumble::platform_singleton_destruct(u32)
    ))
    .dispatch()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        e.map(0x011f_3000, 0x1000);
        e.mem.set_u32(0x011f_3634, 0);
        register_allocator_stubs(e, false);
        let this = alloc_sentinel(e, 0x400);
        e.mem.set_u32(this + 0x3ac, 0x1111);
        let mut next = 0u32;
        for k in 0..case.word(0) {
            let node = alloc_sentinel(e, 8);
            e.mem.set_u32(node, 0x100 + k);
            e.mem.set_u32(node + 4, next);
            next = node;
        }
        e.mem.set_u32(this + 0x3b0, next);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn platform_noops_and_getter_diff() {
    Diff::new(entry!(
        0x00a2_5bb0,
        input_rumble::platform_empty_method_1(u32)
    ))
    .dispatch()
    .inputs(&[Input::Of(&[0, 0x1234_5678])])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a2_5bc0,
        input_rumble::platform_empty_method_2(u32)
    ))
    .dispatch()
    .inputs(&[Input::Of(&[0, 0x1234_5678])])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a2_5bd0,
        input_rumble::platform_empty_method_3(u32)
    ))
    .dispatch()
    .inputs(&[Input::Of(&[0, 0x1234_5678])])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a2_5be0,
        input_rumble::platform_empty_method_4(u32)
    ))
    .dispatch()
    .inputs(&[Input::Of(&[0, 0x1234_5678])])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a2_5d30,
        input_rumble::platform_empty_method_5(u32)
    ))
    .dispatch()
    .inputs(&[Input::Of(&[0, 0x1234_5678])])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a2_5d40,
        input_rumble::platform_empty_method_6(u32)
    ))
    .dispatch()
    .inputs(&[Input::Of(&[0, 0x1234_5678])])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a2_5d90,
        input_rumble::platform_empty_method_7(u32)
    ))
    .dispatch()
    .inputs(&[Input::Of(&[0, 0x1234_5678])])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a2_5db0,
        input_rumble::platform_empty_method_8(u32)
    ))
    .dispatch()
    .inputs(&[Input::Of(&[0, 0x1234_5678])])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a2_5de0,
        input_rumble::platform_empty_method_10(u32)
    ))
    .dispatch()
    .inputs(&[Input::Of(&[0, 0x1234_5678])])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a2_5df0,
        input_rumble::platform_empty_method_11(u32)
    ))
    .dispatch()
    .inputs(&[Input::Of(&[0, 0x1234_5678])])
    .run()
    .assert_same();
    Diff::new(entry!(0x00a2_6300, input_rumble::rumble_noop(u32)))
        .dispatch()
        .inputs(&[Input::Of(&[0, 0x1234_5678])])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00a2_5dc0,
        input_rumble::platform_empty_method_9(u32, u32)
    ))
    .dispatch()
    .inputs(&[Input::Of(&[0, 0x1234_5678]), Input::Of(&[0, 0x99])])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a2_5dd0,
        input_rumble::platform_ignore_value(u32, u32)
    ))
    .dispatch()
    .inputs(&[Input::Of(&[0, 0x1234_5678]), Input::Of(&[0, 0x99])])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a2_5fb0,
        input_rumble::platform_empty_method_12(u32, u32, u32)
    ))
    .dispatch()
    .inputs(&[
        Input::Of(&[0x1234]),
        Input::Of(&[7]),
        Input::Of(&[0xdead_beef]),
    ])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a2_5d50,
        input_rumble::platform_get_word_14278(u32) -> u32
    ))
    .dispatch()
    .inputs(&[Input::Of(&[0, 0x1234_5678, 0xffff_ffff])])
    .setup(|e, case| {
        let this = alloc_sentinel(e, 0x14280);
        e.mem.set_u32(this + 0x14278, case.word(0));
        vec![this]
    })
    .run()
    .assert_same();
}

fn setup_redeemed(e: &mut Engine, mode: u32, initial_bits: u32) -> Vec<u32> {
    map_rdata(e);
    e.map(0x011f_3000, 0x1000);
    e.map(0x0120_2000, 0x1000);
    let settings = alloc_sentinel(e, 0x114);
    e.mem.set_u32(0x011f_35a0, settings);
    e.mem.set_u32(0x0120_2800, 0x6b6b_6b6b);
    let setting = alloc_sentinel(e, 0x10);
    e.mem.set_u32(setting + 4, initial_bits);
    let present = mode & 1 != 0;
    e.mem.set_u32(setting + 8, 0x0108_b5bc);
    e.mem
        .set_u32(settings + 0x10c, if present { setting } else { 0 });
    e.mem.set_u32(settings + 0x110, 0);
    let names: [&[u8]; 5] = [b"classic", b"Tribal", b"CARAVAN", b"Mercenary", b"Unknown"];
    let name_buf = e.mem.alloc(0x20);
    e.mem.set_cstr(name_buf, names[(mode >> 1) as usize % 5]);
    vec![0x7000, name_buf]
}

#[test]
fn redeemed_content_functions_diff() {
    Diff::new(entry!(0x00a2_6020, input_rumble::redeemed_content_is_set(u32, u32) -> bool))
        .dispatch()
        .family(&engine_typed::forms::FORMS)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9]),
            Input::Of(&[0, 0x5, 0xa, 0xf]),
        ])
        .setup(|e, c: &Case| setup_redeemed(e, c.word(0), c.word(1)))
        .run()
        .assert_same();

    Diff::new(entry!(0x00a2_6090, input_rumble::redeemed_content_set(u32, u32) -> bool))
        .dispatch()
        .family(&engine_typed::forms::FORMS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 5, 7, 9]), Input::Of(&[0, 0x5, 0xf])])
        .setup(|e, c: &Case| setup_redeemed(e, c.word(0), c.word(1)))
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a2_6120,
        input_rumble::redeemed_content_clear(u32, u32)
    ))
    .dispatch()
    .family(&engine_typed::forms::FORMS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 5, 7, 9]), Input::Of(&[0, 0x5, 0xf])])
    .setup(|e, c: &Case| setup_redeemed(e, c.word(0), c.word(1)))
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a2_61a0,
        input_rumble::redeemed_content_bit(u32, u32) -> u32
    ))
    .dispatch()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c: &Case| {
        map_rdata(e);
        let names: [&[u8]; 5] = [b"CLASSIC", b"tribal", b"Caravan", b"mErCeNaRy", b"Other"];
        let buf = e.mem.alloc(0x20);
        e.mem.set_cstr(buf, names[c.word(0) as usize]);
        vec![0x7000, buf]
    })
    .run()
    .assert_same();
}

#[test]
fn node_list_destruct_diff() {
    Diff::new(entry!(
        0x00a2_6240,
        input_rumble::node_list_destruct(u32) -> u32
    ))
    .dispatch()
    .inputs(&[Input::Of(&[0, 1, 2, 4])])
    .setup(|e, c: &Case| {
        register_allocator_stubs(e, false);
        let head = alloc_sentinel(e, 8);
        let mut next = 0u32;
        for k in 0..c.word(0) {
            let n = alloc_sentinel(e, 8);
            e.mem.set_u32(n, 0x200 + k);
            e.mem.set_u32(n + 4, next);
            next = n;
        }
        e.mem.set_u32(head, 0x9999);
        e.mem.set_u32(head + 4, next);
        vec![head]
    })
    .run()
    .assert_same();
}

#[test]
fn rumble_attach_and_ramps_diff() {
    Diff::new(entry!(
        0x00a2_6310,
        input_rumble::rumble_attach_channel(u32, u32, u32)
    ))
    .dispatch()
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 450])])
    .setup(|e, c: &Case| {
        let this = alloc_sentinel(e, 0x40);
        let block = alloc_sentinel(e, 0x30);
        e.mem.set_u16(block, 0x3456);
        e.mem.set_u32(block + 8, 900);
        e.mem.set_u32(block + 0xc, c.word(1));
        e.mem.set_u32(block + 0x14, 120);
        e.mem.set_u32(block + 0x1c, 240);
        vec![this, c.word(0), block]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a2_6480,
        input_rumble::rumble_attack_step(u32, u32, u32) -> u32
    ))
    .dispatch()
    .inputs(&[Input::Of(&[0, 7, 13]), Input::Of(&[0, 5, 0x1_0009])])
    .setup(|e, c: &Case| {
        let block = alloc_sentinel(e, 0x30);
        e.mem.set_u32(block + 0x14, c.word(0));
        e.mem.set_u16(block + 0x18, 1200);
        e.mem.set_u16(block + 0x1a, 5000);
        vec![0x7000, block, c.word(1)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a2_64d0,
        input_rumble::rumble_decay_step(u32, u32, u32) -> u32
    ))
    .dispatch()
    .inputs(&[Input::Of(&[0, 9, 17]), Input::Of(&[0, 4, 0x2_000b])])
    .setup(|e, c: &Case| {
        let block = alloc_sentinel(e, 0x30);
        e.mem.set_u32(block + 0x1c, c.word(0));
        e.mem.set_u16(block + 0x20, 4200);
        e.mem.set_u16(block + 0x22, 900);
        vec![0x7000, block, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn rumble_eval_kind_and_wave_diff() {
    Diff::new(entry!(
        0x00a2_6410,
        input_rumble::rumble_eval_kind(u32, u32, u32) -> u16
    ))
    .dispatch()
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        Input::Of(&[12345, 70000]),
        Input::Of(&[37, 180, 273]),
    ])
    .setup(|e, c: &Case| {
        map_rdata(e);
        let block = alloc_sentinel(e, 0x20);
        e.mem.set_u32(block, c.word(1));
        e.mem.set_u32(block + 4, c.word(0));
        vec![0x7000, block, c.word(2)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a2_6a50,
        input_rumble::rumble_eval_wave(u32, u32, u32) -> u16
    ))
    .dispatch()
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[
        Input::Of(&[17321, 54321]),
        Input::Of(&[13, 179, 180, 317, 523]),
    ])
    .setup(|e, c: &Case| {
        map_rdata(e);
        let block = alloc_sentinel(e, 0x20);
        e.mem.set_u32(block, c.word(0));
        vec![0x7000, block, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn rumble_step_channel_diff() {
    Diff::new(entry!(
        0x00a2_6520,
        input_rumble::rumble_step_channel(u32, u32, u32, u32)
    ))
    .dispatch()
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[
        Input::Of(&[0, 1]),                 // which
        Input::Of(&[0, 1, 2, 3, 4]),        // kind
        Input::Of(&[0, 1]),                 // mirrored
        Input::Of(&[0, 37, 137, 237, 500]), // delta / expire
    ])
    .setup(|e, c: &Case| {
        map_rdata(e);
        let which = c.word(0);
        let kind = c.word(1);
        let mirrored = c.word(2);
        let delta = c.word(3);
        let this = alloc_sentinel(e, 0x40);
        let block = alloc_sentinel(e, 0x30);
        let state = alloc_sentinel(e, 8);
        e.mem.set_u32(block, 31743);
        e.mem.set_u32(block + 4, kind);
        e.mem.set_u32(block + 0xc, 211); // odd period so half = 105.5
        e.mem.set_u8(block + 0x10, mirrored as u8);
        e.mem.set_u32(this + 4, block);
        e.mem.set_u32(this + 8, block);
        let duration = if delta == 0 { 0 } else { 400 };
        e.mem.set_u32(this + 0xc, duration);
        e.mem.set_u32(this + 0x18, 25);
        e.mem.set_u32(this + 0x20, duration);
        e.mem.set_u32(this + 0x2c, 25);
        vec![this, which, state, delta]
    })
    .run()
    .assert_same();
}

#[test]
fn list_destruction_frees_each_detached_node_once() {
    let mut e = Engine::new_untyped_for_test();
    e.typed_apply_for_test(&[&engine_typed::dispatch::DISPATCH], "dispatch");
    let head = alloc_sentinel(&mut e, 8);
    let mut nodes = Vec::new();
    let mut tail = head;
    for _ in 0..4 {
        let node = alloc_sentinel(&mut e, 8);
        e.mem.set_u32(tail + 4, node);
        nodes.push(node);
        tail = node;
    }
    e.mem.set_u32(tail + 4, 0);
    e.register_double(super::MEMORY_FREE, |e, a| {
        assert_eq!(e.mem.u32(a[1]), 0);
        assert_eq!(e.mem.u32(a[1] + 4), 0);
        Ret::default()
    });
    e.call_log = Some(Vec::new());
    assert_eq!(input_rumble::node_list_destruct(&mut e, head), head);
    let freed: Vec<_> = e
        .call_log
        .take()
        .unwrap()
        .into_iter()
        .filter(|(addr, _)| *addr == super::MEMORY_FREE)
        .map(|(_, words)| words[1])
        .collect();
    assert_eq!(freed, nodes);
    assert_eq!(e.mem.u64(head), 0);
}
