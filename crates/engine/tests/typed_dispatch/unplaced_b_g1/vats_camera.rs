//! Differential tests for batch `unplaced-b-004` (24 functions: `008001b0`..`0084fc70`).

use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_typed::dispatch::unplaced_b_g1::vats_camera;
use engine_typed::interface::menutopic::MenuTopic;

use super::{
    alloc_sentinel, make_obj, make_vtable, map_rdata, register_allocator_stubs, DispatchDiff,
    ROUNDING_BY_THREAD,
};

const VT_FN: u32 = 0x00fe_4000;

fn map_vats_globals(e: &mut Engine) {
    super::register_win_stubs(e);
    map_rdata(e);
    for page in [
        0x011a_e000u32,
        0x0101_a000,
        0x011d_0000,
        0x011d_1000,
        0x011d_b000,
        0x011d_e000,
        0x011f_4000,
        0x011f_6000,
        0x0120_0000,
        0x0120_1000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_f64(0x0101_a6b0, -1.0);
    // Distinct fractional settings.
    e.mem.set_f32(0x011d_b694 + 4, 0.375);
    e.mem.set_f32(0x011d_b6d8 + 4, 1.375);
    e.mem.set_f32(0x011d_b6e4 + 4, 0.625);
    e.mem.set_f32(0x011d_b714 + 4, 0.28125);
    e.mem.set_f32(0x011d_b720 + 4, 0.4375);
    e.mem.set_f32(0x011d_b750 + 4, 0.8125);
    e.mem.set_i32(0x011d_b75c + 4, 17);
    e.mem.set_f32(0x011d_b778 + 4, 1.1875);
    e.mem.set_f32(0x011d_b79c + 4, 0.9375);
    e.mem.set_f32(0x011d_b7b4 + 4, 2.125);
    e.mem.set_f32(0x011d_1758 + 4, 0.3125);
    e.mem.set_i32(0x011d_0dc8 + 4, 5);
    // Settings read by dispatch::runtime_objects / object_callbacks helpers (008006b0/740/7b0/820/900).
    e.mem.set_f32(0x011d_b6c8 + 4, 0.5625);
    e.mem.set_f32(0x011d_b730 + 4, 1.625);
    e.mem.set_f32(0x011d_b78c + 4, 0.3125);
    e.mem.set_f32(0x011d_b7c4 + 4, 0.75);
    e.mem.set_f32(0x011d_b7d8 + 4, 1.25);
    e.mem.set_u32(0x011f_6394 + 0x14, 1379);
}

// Give the color manager one named item and the trait map a single matching bucket.
fn system_color(e: &mut Engine) {
    e.map(0x011d_8000, 0x1000);
    e.map(0x011f_3000, 0x1000);
    e.map(0x0102_f000, 0x1000);
    e.mem.set_u32(0x0102_f0e4, 0x3b80_8081);
    let name = alloc_sentinel(e, 8);
    e.mem.set_cstr(name, b"Color1");
    let colors = alloc_sentinel(e, 0x10);
    let node = alloc_sentinel(e, 12);
    let vt = make_vtable(e, 8, &[(4, VT_FN)]);
    let color = make_obj(e, 8, vt);
    e.mem.set_u32(color + 4, name);
    e.mem.set_u32(node, 0);
    e.mem.set_u32(node + 8, color);
    e.mem.set_u32(colors, node);
    e.mem.set_u32(0x011d_8a88, colors);
    let map_vt = make_vtable(e, 12, &[(4, VT_FN + 4), (8, VT_FN + 8)]);
    let bucket = alloc_sentinel(e, 4);
    let entry = alloc_sentinel(e, 12);
    e.mem.set_u32(0x011f_32f4, map_vt);
    e.mem.set_u32(0x011f_32fc, bucket);
    e.mem.set_u32(bucket, entry);
    e.mem.set_u32(entry, 0);
    e.mem.set_u32(entry + 4, name);
    e.mem.set_u32(entry + 8, 1);
    e.register_double(VT_FN, |_, _| 0x21df_5affu32.into_ret());
    e.register_double(VT_FN + 4, |_, _| 0u32.into_ret());
    e.register_double(VT_FN + 8, |_, a| u32::from(a[1] == a[2]).into_ret());
}

fn query_slots(e: &mut Engine) -> u32 {
    register_allocator_stubs(e, false);
    let vt = make_vtable(e, 0x20, &[(8, VT_FN + 40), (0x1c, VT_FN + 44)]);
    e.register_double(VT_FN + 40, |_, _| 0u32.into_ret());
    e.register_double(VT_FN + 44, |e, a| {
        assert_eq!(&a[2..], &[4, 1]);
        let pixels = e.mem.u32(a[0] + 4);
        if pixels == u32::MAX {
            return 1u32.into_ret();
        }
        e.mem.set_u32(a[1], pixels);
        0u32.into_ret()
    });
    vt
}

fn pixel_query(e: &mut Engine, vt: u32, pixels: u32) -> u32 {
    let query = make_obj(e, 8, vt);
    e.mem.set_u32(query + 4, pixels);
    let holder = alloc_sentinel(e, 4);
    e.mem.set_u32(holder, query);
    holder
}

fn held_root(e: &mut Engine) -> u32 {
    let root = alloc_sentinel(e, 8);
    e.mem.set_u32(root + 4, 3);
    root
}

#[test]
fn vats_manager_destruct_diff() {
    Diff::new(entry!(0x0080_01b0, vats_camera::vats_manager_destruct(Ptr)))
        .dispatch()
        .family(&engine_typed::cell_refs::CELL_REFS)
        .family(&engine_typed::multibound::MULTIBOUND)
        .family(&engine_typed::pathing::PATHING)
        .family(&engine_typed::scene::SCENE)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c: &Case| {
            let this = alloc_sentinel(e, 0x300);
            let query_vt = query_slots(e);
            for off in [0x8u32, 0x114, 0x2c4, 0x2cc] {
                e.mem.set_u32(this + off, 0);
            }
            for i in 0..0x20u32 {
                e.mem.set_u32(this + 0x14 + i * 8, 0);
                e.mem.set_u32(this + 0x18 + i * 8, 0);
            }
            for i in 0..0x10u32 {
                let eff_a = if c.word(0) != 0 && i % 3 == 0 {
                    pixel_query(e, query_vt, 11 + i)
                } else {
                    0
                };
                let eff_b = if c.word(0) != 0 && i % 5 == 0 {
                    pixel_query(e, query_vt, 31 + i)
                } else {
                    0
                };
                e.mem.set_u32(this + 0x16c + i * 4, eff_a);
                e.mem.set_u32(this + 0x12c + i * 4, eff_b);
            }
            e.mem.set_u32(this + 0xc, 2);

            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn vats_manager_on_idle_diff() {
    Diff::new(entry!(0x0080_0370, vats_camera::vats_manager_on_idle(Ptr)))
        .dispatch()
        .family(&engine_typed::cell_refs::CELL_REFS)
        .family(&engine_typed::game_update::GAME_UPDATE)
        .family(&engine_typed::geometry::GEOMETRY)
        .family(&engine_typed::multibound::MULTIBOUND)
        .family(&engine_typed::scene::SCENE)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c: &Case| {
            map_vats_globals(e);
            let ptd = e.mem.alloc(0x40);
            e.mem.set_u32(ptd + 0x14, 0x1234_5678);
            super::super::crt_fixture::thread_data(e, ptd);
            let mode = c.word(0);
            let this = alloc_sentinel(e, 0x300);
            let query_vt = query_slots(e);
            for i in 0..0x10u32 {
                e.mem.set_u32(this + 0x16c + i * 4, 0);
                e.mem.set_u32(this + 0x12c + i * 4, 0);
                e.mem.set_u8(this + 0x1ac + i, 0);
                e.mem.set_u8(this + 0x119 + i, 1);
            }
            let vt = make_vtable(e, 0x260, &[(0x1d0, VT_FN), (0x22c, VT_FN + 4)]);
            let actor = make_obj(e, 0x40, vt);
            let root_val = if mode == 0 { 0 } else { held_root(e) };
            e.mem.set_u32(this, u32::from(mode == 2));
            e.mem.set_u32(this + 4, actor);
            e.mem.set_u32(this + 8, root_val);
            e.mem
                .set_u32(this + 0x10, if mode == 2 { 1 } else { 0xffff_ffff });
            e.mem.set_u8(this + 0x129, 1);
            e.mem.set_u8(this + 0x284, u8::from(mode == 3));
            e.mem.set_u8(this + 0x298, u8::from(mode == 2 || mode == 4));
            e.mem.set_u8(this + 0x2b4, u8::from(mode == 1));
            e.mem.set_u8(this + 0x2b5, 0);
            e.mem.set_f32(this + 0x288, 121.25);
            e.mem.set_f32(this + 0x28c, 0.375);
            e.mem.set_f32(this + 0x290, 17.5);
            e.mem.set_f32(this + 0x294, 50.25);
            e.mem.set_f32(this + 0x29c, 250.5);
            e.mem.set_f32(this + 0x2a0, 13.25);
            e.mem.set_f32(this + 0x2a4, 0.625);
            e.mem.set_f32(this + 0x2a8, 0.25);
            e.mem.set_f32(this + 0x2b8, 300.5);
            e.mem.set_f32(this + 0x2bc, 0.75);
            e.mem.set_u32(this + 0x2c8, 3);
            if mode >= 2 {
                // Cover success, each failed query, and a slot that is already ready.
                for slot in 0..4u32 {
                    let first =
                        pixel_query(e, query_vt, if slot == 1 { u32::MAX } else { 7 + slot });
                    let second =
                        pixel_query(e, query_vt, if slot == 3 { u32::MAX } else { 23 + slot });
                    e.mem.set_u32(this + 0x16c + slot * 4, first);
                    e.mem.set_u32(this + 0x12c + slot * 4, second);
                }
                e.mem.set_u8(this + 0x1ac + 2, 1);
            }
            e.register_double(VT_FN, move |_, _| root_val.into_ret());
            e.register_double(VT_FN + 4, move |_, _| u32::from(mode == 4).into_ret());

            e.mem.set_u32(0x011f_4748, 0x9000);
            e.register_double(0x004a_0370, |_, _| Ret::default());
            e.register_double(0x004a_03c0, |_, _| Ret::default());
            // The noise sampler reads the permutation and gradients for two adjacent cells.
            for page in [
                0x0101_5000,
                0x0101_7000,
                0x0102_0000,
                0x0103_4000,
                0x0120_3000,
                0x0120_4000,
            ] {
                e.map(page, 0x1000);
            }
            e.mem.set_f64(0x0103_4208, 6.0);
            e.mem.set_f64(0x0101_5a38, 15.0);
            e.mem.set_f64(0x0102_0758, 10.0);
            e.mem.set_f64(0x0101_2060, 0.0);
            e.mem.set_f64(0x0101_7a10, 4096.0);
            e.mem.set_f32(0x0120_4360, 1.0);
            for k in 0..256 {
                e.mem.set_u32(0x0120_3b58 + k * 4, 255 - k);
                e.mem.set_f32(
                    0x0120_3350 + k * 4,
                    if k % 2 == 0 { -0.375 } else { 0.8125 },
                );
            }
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn vats_scan_update_diff() {
    const NOW: &[u32] = &[12.375f32.to_bits(), 987.625f32.to_bits()];
    const START: &[u32] = &[10.125f32.to_bits(), 5.875f32.to_bits()];
    Diff::new(entry!(0x0080_0870, vats_camera::vats_scan_update(Ptr, u32)))
        .dispatch()
        .family(&engine_typed::game_update::GAME_UPDATE)
        .family(&engine_typed::multibound::MULTIBOUND)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(NOW), Input::Of(START)])
        .setup(|e, c: &Case| {
            map_vats_globals(e);
            let ptd = e.mem.alloc(0x40);
            e.mem.set_u32(ptd + 0x14, 0x7654_3211);
            super::super::crt_fixture::thread_data(e, ptd);
            let this = alloc_sentinel(e, 0x300);
            e.mem.set_u8(this + 0x284, 1);
            e.mem.set_u32(this + 0x288, c.word(1));
            e.mem.set_f32(this + 0x290, 11.375);

            vec![this, c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn vats_visibility_ratio_and_clear_flag_diff() {
    Diff::new(entry!(
        0x0080_0a00,
        vats_camera::vats_visibility_ratio(Ptr, u32, u32) -> bool
    ))
    .dispatch()
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2])])
    .setup(|e, c: &Case| {
        map_vats_globals(e);
        let this = alloc_sentinel(e, 0x300);
        let out = alloc_sentinel(e, 4);
        let idx = c.word(0);
        let mode = c.word(1);
        e.mem.set_u8(this + 0x1ac + idx, u8::from(mode != 0));
        e.mem
            .set_u32(this + 0x1bc + idx * 4, if mode == 2 { 13 } else { 0 });
        e.mem.set_u32(this + 0x1fc + idx * 4, 37);
        vec![this, idx, out]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x0080_0a90, vats_camera::vats_clear_flag(Ptr)))
        .dispatch()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c: &Case| {
            let this = alloc_sentinel(e, 0x200);
            e.mem.set_u8(this + 0x118, c.word(0) as u8);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn vats_set_add_select_target_diff() {
    Diff::new(entry!(
        0x0080_0ac0,
        vats_camera::vats_set_target(Ptr, u32, u32, u8)
    ))
    .dispatch()
    .family(&engine_typed::cell_refs::CELL_REFS)
    .family(&engine_typed::multibound::MULTIBOUND)
    .family(&engine_typed::game_update::GAME_UPDATE)
    .family(&engine_typed::scene::SCENE)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[
        Input::Of(&[0, 1, 2]),        // 0=null actor, 1=same root, 2=diff root
        Input::Of(&[2, 0xffff_ffff]), // index
        Input::Of(&[0, 1]),           // flag
    ])
    .setup(|e, c: &Case| {
        map_vats_globals(e);
        let this = alloc_sentinel(e, 0x300);
        let query_vt = query_slots(e);
        let vt = make_vtable(e, 0x200, &[(0x1d0, VT_FN)]);
        let actor = if c.word(0) == 0 {
            0
        } else {
            make_obj(e, 0x40, vt)
        };
        let held = held_root(e);
        let root = if c.word(0) == 1 { held } else { held_root(e) };
        e.mem.set_u32(this + 8, held);
        e.mem.set_u8(this + 0x129, 1);
        e.mem.set_u8(this + 0x2b4, u8::from(c.word(0) == 2));
        let first = pixel_query(e, query_vt, 7);
        let second = pixel_query(e, query_vt, 43);
        e.mem.set_u32(this + 0x16c + 8, first);
        e.mem.set_u32(this + 0x12c + 8, second);
        e.register_double(VT_FN, move |_, _| root.into_ret());
        vec![this, actor, c.word(1), c.word(2)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x0080_0d50, vats_camera::vats_add_actor(Ptr, Ptr)))
        .dispatch()
        .family(&engine_typed::scene::SCENE)
        .family(&engine_typed::shader::SHADER)
        .family(&engine_typed::wrapped::WRAPPED)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c: &Case| {
            let this = alloc_sentinel(e, 0x300);
            let vt = make_vtable(e, 0x200, &[(0x1d0, VT_FN)]);
            let actor = make_obj(e, 0x40, vt);
            match c.word(0) {
                0 => {
                    // Already present.
                    e.mem.set_u32(this + 0xc, 2);
                    e.mem.set_u32(this + 0x14, 0x1111);
                    e.mem.set_u32(this + 0x1c, actor);
                }
                1 => {
                    // Full (count == 0x1f -> count + 1 >= 0x20).
                    e.mem.set_u32(this + 0xc, 0x1f);
                    for i in 0..0x1fu32 {
                        e.mem.set_u32(this + 0x14 + i * 8, 0x1000 + i * 4);
                    }
                }
                2 => {
                    // Add when primary actor (+4) is 0.
                    e.mem.set_u32(this + 0xc, 1);
                    e.mem.set_u32(this + 0x14, 0x1111);
                    e.mem.set_u32(this + 4, 0);
                }
                _ => {
                    // Add when primary actor (+4) is non-zero.
                    e.mem.set_u32(this + 0xc, 1);
                    e.mem.set_u32(this + 0x14, 0x1111);
                    e.mem.set_u32(this + 4, 0x2222);
                }
            }
            super::register_win_stubs(e);
            let root = held_root(e);
            e.mem.set_u32(this + 8, 0);
            e.mem.set_u32(this + 0x20, 0);
            e.mem.set_u32(this + 0x28, 0);
            e.register_double(VT_FN, move |_, _| root.into_ret());
            vec![this, actor]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x0080_0e50,
        vats_camera::vats_select_actor(Ptr, Ptr)
    ))
    .dispatch()
    .family(&engine_typed::scene::SCENE)
    .family(&engine_typed::shader::SHADER)
    .family(&engine_typed::wrapped::WRAPPED)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c: &Case| {
        let this = alloc_sentinel(e, 0x300);
        let vt = make_vtable(e, 0x200, &[(0x1d0, VT_FN)]);
        let actor = make_obj(e, 0x40, vt);
        match c.word(0) {
            0 => {
                e.mem.set_u32(this + 0xc, 2);
                e.mem.set_u32(this + 0x14, 0x1111);
                e.mem.set_u32(this + 0x1c, actor);
            }
            1 => {
                e.mem.set_u32(this + 0xc, 1);
                e.mem.set_u32(this + 0x14, 0x1111);
                e.mem.set_u32(this + 4, 0);
            }
            _ => {
                e.mem.set_u32(this + 0xc, 0x20);
                for i in 0..0x20u32 {
                    e.mem.set_u32(this + 0x14 + i * 8, 0x1000 + i * 4);
                }
            }
        }
        super::register_win_stubs(e);
        let root = held_root(e);
        e.mem.set_u32(this + 8, 0);
        e.mem.set_u32(this + 0x20, 0);
        e.mem.set_u32(this + 0x28, 0);
        e.register_double(VT_FN, move |_, _| root.into_ret());
        vec![this, actor]
    })
    .run()
    .assert_same();
}

#[test]
fn vats_draw_target_and_list_diff() {
    Diff::new(entry!(
        0x0080_1450,
        vats_camera::vats_draw_target(Ptr, u8, u32)
    ))
    .dispatch()
    .family_with_doubles(&engine_typed::ai::AI)
    .family_with_doubles(&engine_typed::ai_queries::AI_QUERIES)
    .family(&engine_typed::animation::ANIMATION)
    .family_with_doubles(&engine_typed::cell_refs::CELL_REFS)
    .family_with_doubles(&engine_typed::draw::DRAW)
    .family_with_doubles(&engine_typed::extra_data::EXTRA_DATA)
    .family_with_doubles(&engine_typed::forms::FORMS)
    .family_with_doubles(&engine_typed::game_update::GAME_UPDATE)
    .family_with_doubles(&engine_typed::multibound::MULTIBOUND)
    .family_with_doubles(&engine_typed::scene::SCENE)
    .family_with_doubles(&engine_typed::shader::SHADER)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]), // 0=no actor, 1=part 0xe, 2=part 0 + switches, 3=mode 1
        Input::Of(&[0, 1]),       // flag
    ])
    .setup(|e, c: &Case| {
        let this = alloc_sentinel(e, 0x300);
        let vt_actor = make_vtable(
            e,
            0x200,
            &[(0x100, VT_FN), (0x1d0, VT_FN + 4), (0x1e8, VT_FN + 8)],
        );
        let vt_proc = make_vtable(e, 0x1c0, &[(0x190, VT_FN + 12)]);
        let vt_base = make_vtable(e, 0x1a0, &[(0x180, VT_FN + 16)]);
        let vt_root = make_vtable(e, 0xc0, &[(0x9c, VT_FN + 20)]);
        let proc_obj = make_obj(e, 0x40, vt_proc);
        let base_obj = make_obj(e, 0x40, vt_base);
        let root_obj = make_obj(e, 0x100, vt_root);
        // NiNode child array at +0xa0 (0 children in this test; walk_skins tested directly below).
        e.mem.set_u16(root_obj + 0xa6, 0);
        let actor = make_obj(e, 0x80, vt_actor);
        e.mem.set_u32(actor + 0x68, proc_obj);
        let mode_case = c.word(0);
        e.mem
            .set_u32(this + 4, if mode_case == 0 { 0 } else { actor });
        e.mem.set_u32(this + 8, root_obj);
        e.mem.set_u32(this + 0x2cc, 0x9100);
        e.mem.set_u8(this + 0x129, 1);
        e.mem.set_u8(this + 0x2b4, 0);
        e.mem
            .set_u32(this + 0x23c, if mode_case == 1 { 0xe } else { 0 });
        e.mem.set_i32(this + 0x240, 2);
        e.mem.set_u32(this + 0x244, 1);
        e.mem.set_u32(this + 0x248, 2);
        e.register_double(VT_FN, |_, _| 1u32.into_ret());
        e.register_double(VT_FN + 4, move |_, _| root_obj.into_ret());
        e.register_double(VT_FN + 8, |_, _| 0u32.into_ret());
        e.register_double(VT_FN + 12, |_, _| 0x6100u32.into_ret());
        // The resolver can change the active key or one of the additional part keys.
        let lookup = e.mem.alloc(4);
        e.mem.set_u32(lookup, 0);
        e.register_double(VT_FN + 16, move |e, _| {
            if mode_case == 3 {
                let step = e.mem.u32(lookup);
                e.mem.set_u32(lookup, step + 1);
                if step == 0 {
                    e.mem.set_u32(this + 0x23c, 5);
                } else if step == 1 {
                    e.mem.set_u32(this + 0x244, 6);
                }
            }
            0x6200u32.into_ret()
        });
        e.register_double(VT_FN + 20, |_, a| (0x6300 + (a[1] & 0xf)).into_ret());
        e.register_double(0x0043_c4b0, |_, _| 0x7000u32.into_ret());
        e.register_double(0x0045_c670, |_, _| 0x7100u32.into_ret());
        e.register_double(0x008d_80e0, |_, _| 0x7200u32.into_ret());
        e.register_double(0x004a_0fd0, |_, _| Ret::default());
        e.register_double(0x004f_b0b0, |_, _| Ret::default());
        e.register_double(0x0066_29f0, |_, _| 0x7300u32.into_ret());
        e.register_double(0x00b6_bee0, |_, _| Ret::default());
        e.register_double(0x0045_6610, |_, _| 0u32.into_ret());
        e.register_double(0x0045_0f90, |_, _| Ret::default());
        e.register_double(0x0041_81e0, move |_, _| base_obj.into_ret());
        e.register_double(0x005e_50f0, move |e, a| {
            if mode_case == 3 {
                let step = e.mem.u32(lookup);
                assert_eq!(a[1], [5, 6, 2][step as usize - 1]);
            }
            if a[1] == 2 { 0u32 } else { 0x6400 + a[1] }.into_ret()
        });
        e.register_double(0x007f_a950, |_, a| (a[0] + 0x10).into_ret());
        e.register_double(0x0043_8170, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            a[0].into_ret()
        });
        e.register_double(0x0043_81b0, |_, _| Ret::default());
        e.register_double(0x00b6_c0d0, |_, _| 0u32.into_ret());
        e.register_double(0x0043_f220, |_, _| 0u32.into_ret());
        e.register_double(0x005e_4810, |_, _| Ret::default());
        vec![this, c.word(1), u32::from(mode_case == 3)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x0080_1880, vats_camera::vats_draw_list(Ptr)))
        .dispatch()
        .family_with_doubles(&engine_typed::ai::AI)
        .family_with_doubles(&engine_typed::cell_refs::CELL_REFS)
        .family_with_doubles(&engine_typed::culling::CULLING)
        .family_with_doubles(&engine_typed::draw::DRAW)
        .family_with_doubles(&engine_typed::game_update::GAME_UPDATE)
        .family_with_doubles(&engine_typed::magic::MAGIC)
        .family_with_doubles(&engine_typed::multibound::MULTIBOUND)
        .family_with_doubles(&engine_typed::scene::SCENE)
        .family_with_doubles(&engine_typed::shader::SHADER)
        .inputs(&[Input::Of(&[0, 1, 3])])
        .setup(|e, c: &Case| {
            let this = alloc_sentinel(e, 0x300);
            e.mem.set_i32(this + 0xc, c.word(0) as i32);
            e.mem.set_i32(this + 0x10, 1);
            e.mem.set_u32(this + 0x2cc, 0x9100);
            for i in 0..3u32 {
                e.mem.set_u32(this + 0x18 + i * 8, 0x5000 + i * 0x10);
            }
            e.register_double(0x0043_c4b0, |_, _| 0x7000u32.into_ret());
            e.register_double(0x0045_c670, |_, _| 0x7100u32.into_ret());
            e.register_double(0x008d_80e0, |_, _| 0x7200u32.into_ret());
            e.register_double(0x004a_0fd0, |_, _| Ret::default());
            e.register_double(0x0066_29f0, |_, _| 0x7300u32.into_ret());
            e.register_double(0x004e_9bb0, |_, _| Ret::default());
            e.register_double(0x0041_fd00, |_, _| Ret::default());
            e.register_double(0x0045_bbe0, |_, _| 0x7400u32.into_ret());
            e.register_double(0x00a6_94a0, |_, _| Ret::default());
            e.register_double(0x00ba_91a0, |_, _| Ret::default());
            e.register_double(0x00b6_bee0, |_, _| Ret::default());
            e.register_double(0x00b6_c0d0, |_, _| 0u32.into_ret());
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn vats_shaders_diff() {
    let setup_shader = |e: &mut Engine, mode: u32, flag: u32| -> Vec<u32> {
        map_vats_globals(e);
        let this = alloc_sentinel(e, 0x300);
        e.mem.set_u8(this + 0x284, u8::from(mode & 1 != 0));
        e.mem.set_u8(this + 0x298, u8::from(mode & 2 != 0));
        e.mem.set_f32(this + 0x28c, 0.375);
        e.mem.set_f32(this + 0x2a8, 0.687_513);
        e.mem.set_f32(this + 0x2ac, -0.281_249_8);
        e.mem.set_f32(this + 0x2b0, 0.562_493);
        e.mem.set_f32(this + 0x2bc, 0.875);
        e.mem.set_f32(this + 0x2c0, 0.3125);
        let held = held_root(e);
        e.mem.set_u32(this + 0x2c4, held);
        let texture = alloc_sentinel(e, 0x34);
        let image = held_root(e);
        e.mem.set_u32(texture + 0x30, image);
        e.map(0x011f_9000, 0x1000);
        let manager = alloc_sentinel(e, 12);
        let effects = alloc_sentinel(e, 0x30);
        e.mem.set_u32(0x011f_91ac, manager);
        e.mem.set_u32(manager + 8, effects);
        e.mem.set_u32(effects + 0x28, 0x7928);
        e.mem.set_u32(effects + 0x2c, 0x792c);
        system_color(e);
        e.register_double(0x004f_15a0, |_, _| Ret::default());
        vec![this, 1, texture, 2, flag]
    };

    Diff::new(entry!(
        0x0080_1ad0,
        vats_camera::vats_apply_fade_shader(Ptr, u32, u32, u32, u8)
    ))
    .dispatch()
    .family(&engine_typed::ai::AI)
    .family(&engine_typed::cell_refs::CELL_REFS)
    .family(&engine_typed::extra_data::EXTRA_DATA)
    .family(&engine_typed::game_update::GAME_UPDATE)
    .family(&engine_typed::interface::INTERFACE)
    .family(&engine_typed::ai_queries::AI_QUERIES)
    .family(&engine_typed::scene::SCENE)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(move |e, c: &Case| setup_shader(e, c.word(0), 1))
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0080_1bb0,
        vats_camera::vats_apply_glow_shader(Ptr, u32, u32, u32, u8)
    ))
    .dispatch()
    .family(&engine_typed::ai::AI)
    .family(&engine_typed::cell_refs::CELL_REFS)
    .family(&engine_typed::extra_data::EXTRA_DATA)
    .family(&engine_typed::game_update::GAME_UPDATE)
    .family(&engine_typed::interface::INTERFACE)
    .family(&engine_typed::ai_queries::AI_QUERIES)
    .family(&engine_typed::scene::SCENE)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1])])
    .setup(move |e, c: &Case| setup_shader(e, c.word(0), c.word(1)))
    .run()
    .assert_same();
}

#[test]
fn vats_hide_and_restore_parts_diff() {
    let setup_parts = |e: &mut Engine, mode: u32| -> Vec<u32> {
        map_vats_globals(e);
        let this = alloc_sentinel(e, 0x300);
        let vt_actor = make_vtable(
            e,
            0x200,
            &[(0x100, VT_FN), (0x1d0, VT_FN + 4), (0x1e8, VT_FN + 28)],
        );
        e.register_double(VT_FN + 28, |_, _| 0u32.into_ret());
        let vt_child = make_vtable(e, 0x30, &[(0xc, VT_FN + 8), (0x18, VT_FN + 12)]);
        let vt_base = make_vtable(e, 0x1a0, &[(0x180, VT_FN + 16)]);
        let vt_root = make_vtable(e, 0xc0, &[(0x9c, VT_FN + 20)]);
        let vt_rtti = make_vtable(e, 0x20, &[(0x8, VT_FN + 24)]);
        let actor = make_obj(e, 0x80, vt_actor);
        let root = make_obj(e, 0xc0, vt_root);
        let child_skinned = make_obj(e, 0x40, vt_child);
        let child_plain = make_obj(e, 0x40, vt_child);
        let skin_obj = make_obj(e, 0x20, vt_rtti);
        let children = e.mem.alloc(8);
        e.mem.set_u32(children, child_skinned);
        e.mem.set_u32(children + 4, child_plain);
        e.mem.set_u32(root + 0xa0, children);
        e.mem.set_u16(root + 0xa6, 2);
        let base_obj = make_obj(e, 0x40, vt_base);
        e.mem.set_u32(this + 4, actor);
        e.mem.set_u32(this + 0x23c, mode);
        e.mem.set_i32(this + 0x240, 2);
        e.mem.set_u32(this + 0x244, 2);
        e.mem.set_u32(this + 0x248, 5);
        // Set up NiRTTI match for cast_if(0x011f49d8, skin_obj): rtti at 0x011f49d8.
        let rtti_ptr = 0x011f_49d8u32;
        e.register_double(VT_FN, move |_, _| u32::from(mode != 99).into_ret());
        e.register_double(VT_FN + 4, move |_, _| root.into_ret());
        let list = alloc_sentinel(e, 0xb0);
        let slots = alloc_sentinel(e, 8);
        e.mem.set_u32(list + 0xa0, slots);
        e.mem.set_u16(list + 0xa6, 2);
        e.mem.set_u32(slots, 0);
        e.mem.set_u32(slots + 4, child_skinned);
        e.register_double(VT_FN + 8, move |_, _| {
            if mode == 0 { list } else { 0 }.into_ret()
        });
        e.register_double(VT_FN + 12, move |_, _| skin_obj.into_ret());
        e.register_double(VT_FN + 16, |_, _| 0x6200u32.into_ret());
        e.register_double(VT_FN + 20, |_, _| 0x6300u32.into_ret());
        e.register_double(VT_FN + 24, move |_, _| rtti_ptr.into_ret());
        e.register_double(0x0049_10d0, move |_, a| {
            u32::from(a[0] == child_skinned).into_ret()
        });
        e.register_double(0x0043_fad0, move |_, _| skin_obj.into_ret());
        e.register_double(0x0045_0f90, |_, _| Ret::default());
        e.register_double(0x0041_81e0, move |_, _| base_obj.into_ret());
        e.register_double(0x005e_50f0, |_, _| 0x6400u32.into_ret());
        e.register_double(0x007f_a950, |_, _| 0x6500u32.into_ret());
        e.register_double(0x0043_8170, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            a[0].into_ret()
        });
        e.register_double(0x0043_81b0, |_, _| Ret::default());
        e.register_double(0x0043_f220, |_, _| 0u32.into_ret());
        e.register_double(0x005e_4810, |_, _| Ret::default());
        vec![this]
    };

    Diff::new(entry!(0x0080_1da0, vats_camera::vats_hide_other_parts(Ptr)))
        .dispatch()
        // The translated RTTI wrapper calls its cast directly.
        .translation_calls_plainly(&[0x0065_3290])
        .family_with_doubles(&engine_typed::ai_queries::AI_QUERIES)
        .family_with_doubles(&engine_typed::animation::ANIMATION)
        .family_with_doubles(&engine_typed::cell_refs::CELL_REFS)
        .family_with_doubles(&engine_typed::extra_data::EXTRA_DATA)
        .family_with_doubles(&engine_typed::forms::FORMS)
        .family_with_doubles(&engine_typed::scene::SCENE)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 0xe, 0xf, 99])])
        .setup(move |e, c: &Case| setup_parts(e, c.word(0)))
        .run()
        .assert_same();

    Diff::new(entry!(0x0080_22c0, vats_camera::vats_restore_parts(Ptr)))
        .dispatch()
        // The translated RTTI wrapper calls its cast directly.
        .translation_calls_plainly(&[0x0065_3290])
        .family_with_doubles(&engine_typed::ai_queries::AI_QUERIES)
        .family_with_doubles(&engine_typed::animation::ANIMATION)
        .family_with_doubles(&engine_typed::cell_refs::CELL_REFS)
        .family_with_doubles(&engine_typed::extra_data::EXTRA_DATA)
        .family_with_doubles(&engine_typed::forms::FORMS)
        .family_with_doubles(&engine_typed::scene::SCENE)
        .inputs(&[Input::Of(&[0, 2, 0xe, 0xf, 99])])
        .setup(move |e, c: &Case| setup_parts(e, c.word(0)))
        .run()
        .assert_same();
}

#[test]
fn vats_flush_and_debug_table_diff() {
    Diff::new(entry!(0x0080_26b0, vats_camera::vats_flush_queries(Ptr)))
        .dispatch()
        .family(&engine_typed::cell_refs::CELL_REFS)
        .family(&engine_typed::multibound::MULTIBOUND)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c: &Case| {
            let this = alloc_sentinel(e, 0x300);
            let query_vt = query_slots(e);
            for i in 0..0xfu32 {
                e.mem.set_u8(this + 0x119 + i, 1);
                let first = if c.word(0) != 0 && i % 4 == 0 {
                    pixel_query(e, query_vt, 11 + i)
                } else {
                    0
                };
                let second = if c.word(0) != 0 && i % 3 == 0 {
                    pixel_query(e, query_vt, 31 + i)
                } else {
                    0
                };
                e.mem.set_u32(this + 0x12c + i * 4, first);
                e.mem.set_u32(this + 0x16c + i * 4, second);
            }
            vec![this]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x0080_2880,
        vats_camera::debug_table_list_names(Ptr, u32)
    ))
    .dispatch()
    .inputs(&[Input::Of(&[0, 3, 7])])
    .setup(|e, c: &Case| {
        map_vats_globals(e);
        let count = c.word(0);
        let this = alloc_sentinel(e, 0x20 + 7 * 0x44);
        e.mem.set_i32(this + 0x14, count as i32);
        for i in 0..count {
            let entry_addr = this + 0x20 + i * 0x44;
            let s = format!("Item{i}");
            e.mem.set_cstr(entry_addr, s.as_bytes());
        }
        e.register_double(VT_FN, |_, _| Ret::default());
        vec![this, VT_FN]
    })
    .run()
    .assert_same();
}

/// The CRT atan2 descriptor and argument classes used for beam pitch and heading.
fn beam_angle_tables(e: &mut Engine) {
    e.map(0x011c_2000, 0x1000);
    let at = 0x011c_26a0;
    e.mem.write(at, b"\x05atan2");
    e.mem.write(at + 0xd, &[2, 0x10]);
    for (i, target) in [
        0x00ed_7cbcu32,
        0x00ed_7d38,
        0x00ed_268f,
        0x00ed_7d15,
        0x00ed_7d15,
        0x00ed_7d15,
        0x00ed_268f,
        0x00ed_7d15,
        0x00ed_268d,
        0x00ed_268d,
        0x00ed_26b7,
        0x00ed_268d,
        0x00ed_7d38,
        0x00ed_7d38,
        0x00ed_268f,
        0x00ed_26f6,
    ]
    .into_iter()
    .enumerate()
    {
        e.mem.set_u32(at + 0x10 + 4 * i as u32, target);
    }
    e.mem.write(
        0x011c_1d1c,
        &[8, 4, 8, 8, 8, 4, 8, 8, 0, 4, 0xc, 8, 0, 4, 0xc, 8],
    );
}

trait BeamDiff {
    fn beam_projectile(self) -> Self;
}

impl BeamDiff for Diff {
    fn beam_projectile(self) -> Self {
        self.family(&engine_typed::dispatch::DISPATCH)
            .family(&engine_core::typed::leaf::LEAVES)
            .family(&engine_typed::draw_f::DRAW_F)
            // Point length and loaded 3D use plain Rust helpers in their translations.
            .translation_calls_plainly(&[
                0x0040_19d0,
                0x0043_b560,
                0x0043_b540,
                0x0043_b5b0,
                0x0043_b5f0,
                0x0043_b5d0,
            ])
            .family_with_doubles(&engine_typed::ai::AI)
            .family_with_doubles(&engine_typed::animation::ANIMATION)
            .family_with_doubles(&engine_typed::cell_refs::CELL_REFS)
            .family_with_doubles(&engine_typed::distant_terrain::DISTANT_TERRAIN)
            .family_with_doubles(&engine_typed::draw::DRAW)
            .family_with_doubles(&engine_typed::forms::FORMS)
            .family(&engine_typed::game_update::GAME_UPDATE)
            .family_with_doubles(&engine_typed::magic::MAGIC)
            .family_with_doubles(&engine_typed::nimain::NIMAIN)
            .family_with_doubles(&engine_typed::particles::PARTICLES)
            .family(&engine_typed::pathing::PATHING)
            .family_with_doubles(&engine_typed::scripts::SCRIPTS)
            .family_with_doubles(&engine_typed::shader::SHADER)
            .control_words(ROUNDING_BY_THREAD)
            .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    }
}

#[test]
fn beam_projectile_finish_load_game_diff() {
    let setup = |e: &mut Engine, c: &Case| {
        map_vats_globals(e);
        beam_angle_tables(e);
        register_allocator_stubs(e, false);
        let mode = c.word(0);
        let vt_this = make_vtable(
            e,
            0x320,
            &[(0x1d0, VT_FN), (0x1f4, VT_FN + 4), (0x308, VT_FN + 8)],
        );
        let vt_proc = make_vtable(e, 0x40, &[(0x2c, VT_FN + 12)]);
        let vt_shooter = make_vtable(e, 0x200, &[(0x100, VT_FN + 16), (0x1d0, VT_FN + 20)]);
        let this = make_obj(e, 0xd0, vt_this);
        let proc_obj = make_obj(e, 0x40, vt_proc);
        let shooter = make_obj(e, 0x40, vt_shooter);
        let point = alloc_sentinel(e, 12);
        e.mem.set_f32(point, 1.375_071);
        e.mem.set_f32(point + 4, -2.625);
        e.mem.set_f32(point + 8, 3.125);
        e.mem
            .set_u32(0x011d_ea3c, if mode == 0 { shooter } else { 0x9999 });
        let pending = alloc_sentinel(e, 0x30);
        e.mem.set_f32(pending, 4.125);
        e.mem.set_f32(pending + 4, -1.250_031);
        e.mem.set_f32(pending + 8, 0.875);
        e.mem.set_f32(pending + 0x1c, 12.5);
        let target_list = alloc_sentinel(e, 16);
        e.mem.set_u16(target_list, 2);
        e.mem.set_u32(target_list + 4, 0x101);
        e.mem.set_u32(target_list + 8, 0x102);
        e.mem
            .set_u32(pending + 0x20, if mode == 6 { 0 } else { target_list });
        e.mem.set_f32(this + 0x88, 1.625);
        e.mem.set_u32(this + 0xa8, 0x8000);
        e.mem.set_u32(this + 0xac, if mode == 3 { 2 } else { 1 });
        e.mem
            .set_u32(this + 0xb0, if mode == 0 { 0 } else { pending });
        e.mem
            .set_u32(this + 0xb4, if mode == 4 { 0 } else { 0x8100 });
        e.mem
            .set_u32(this + 0xbc, if mode == 1 { 0x8200 } else { 0 });
        e.register_double(VT_FN, |_, _| 0x5100u32.into_ret());
        e.register_double(VT_FN + 4, move |_, _| point.into_ret());
        e.register_double(VT_FN + 8, |_, _| Ret::default());
        e.register_double(VT_FN + 12, move |_, _| {
            if mode == 2 { 0u32 } else { shooter }.into_ret()
        });
        e.register_double(VT_FN + 16, move |_, _| u32::from(mode == 1).into_ret());
        e.register_double(VT_FN + 20, |_, _| 0x5200u32.into_ret());
        e.register_double(0x0093_2520, |_, _| Ret::default());
        e.register_double(0x0093_06d0, move |_, _| {
            if mode == 0 { 0u32 } else { 0x5300 }.into_ret()
        });
        e.register_double(0x0091_85e0, move |_, _| {
            if mode == 5 { 0 } else { proc_obj }.into_ret()
        });
        e.register_double(0x0093_1ed0, |_, a| a[1].into_ret());
        e.register_double(0x004a_3a20, |_, _| 9u32.into_ret());
        e.register_double(0x004b_5260, move |_, _| {
            if mode == 3 || mode == 7 { 0x5400u32 } else { 0 }.into_ret()
        });
        let collision_object = alloc_sentinel(e, 0x10);
        e.mem.set_u32(collision_object + 8, 0);
        e.register_double(0x006f_a820, move |_, _| {
            if mode == 7 { 0 } else { collision_object }.into_ret()
        });
        e.register_double(0x005d_be10, |_, _| 5u32.into_ret());
        e.register_double(0x0070_c440, |e, a| {
            e.mem.set_u32(a[1], 0x22);
            Ret::default()
        });
        e.register_double(0x004a_39f0, |e, a| {
            e.mem.set_u32(a[0], e.mem.u32(a[0]) | a[1]);
            Ret::default()
        });
        e.register_double(0x0059_ce80, |e, a| {
            e.mem.set_u32(a[0], e.mem.u32(a[0]) ^ a[1]);
            Ret::default()
        });
        e.register_double(0x0081_0ff0, |_, _| Ret::default());

        e.register_double(0x0080_fae0, |_, _| Ret::default());
        e.register_double(0x0044_0460, |_, _| Ret::default());
        e.register_double(0x004f_0160, |_, _| Ret::default());
        e.register_double(0x0045_bb80, move |_, _| point.into_ret());
        e.register_double(0x00bc_28b0, |_, _| Ret::default());
        e.register_double(0x00a5_9780, |_, _| Ret::default());
        e.register_double(0x0043_fa80, |_, _| Ret::default());
        e.register_double(0x00ee_8990, |_, _| 0u32.into_ret());
        e.register_double(0x0081_33d0, |_, _| Ret::default());
        e.register_double(0x0081_0f90, |_, _| Ret::default());
        e.register_double(0x0082_5550, |_, a| {
            if a[0] == 0x101 { 0x6600u32 } else { 0 }.into_ret()
        });
        vec![this, 1, 2]
    };
    // Compare the entire call trace with the translated CRT, including both sqrt helpers.
    Diff::new(entry!(
        0x0081_4d40,
        vats_camera::beam_projectile_finish_load_game(Ptr, u32, u32)
    ))
    .beam_projectile()
    .setup(setup)
    .goes_by_address(&[0x00ec_6054, 0x004b_5550])
    .run()
    .assert_same();
    // Native sqrt inlines its loader and body on finite positive arguments.
    Diff::new(entry!(
        0x0081_4d40,
        vats_camera::beam_projectile_finish_load_game(Ptr, u32, u32)
    ))
    .beam_projectile()
    .setup(setup)
    .family(&engine_typed::crt::CRT)
    .ignore_calls(&[0x00ed_27c5, 0x00ec_605d])
    .run()
    .assert_same();
}

#[test]
fn magic_target_update_effects_of_kind_diff() {
    Diff::new(entry!(
        0x0082_4110,
        vats_camera::magic_target_update_effects_of_kind(Ptr, u32)
    ))
    .dispatch()
    .family_with_doubles(&engine_typed::ai_queries::AI_QUERIES)
    .family_with_doubles(&engine_typed::interface::INTERFACE)
    .family_with_doubles(&engine_typed::magic::MAGIC)
    .family_with_doubles(&engine_typed::multibound::MULTIBOUND)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .setup(|e, c: &Case| {
        map_vats_globals(e);
        let mode = c.word(0);
        let owner = alloc_sentinel(e, 0x100);
        e.mem
            .set_u32(owner + 0x68, if mode == 1 { 0 } else { 0x5100 });
        let this = owner + 0x94;
        let vt_this = make_vtable(e, 0x20, &[(0x4, VT_FN), (0x8, VT_FN + 4), (0xc, VT_FN + 8)]);
        let vt_ref = make_vtable(e, 0x200, &[(0x1d0, VT_FN + 12)]);
        let vt_eff = make_vtable(e, 0x60, &[(0x54, VT_FN + 16)]);
        e.mem.set_u32(this, vt_this);
        let ref_obj = make_obj(e, 0x20, vt_ref);
        let eff1 = make_obj(e, 0x20, vt_eff);
        let eff2 = make_obj(e, 0x20, vt_eff);
        let eff3 = make_obj(e, 0x20, vt_eff);
        e.mem.set_u32(eff1 + 8, 7);
        e.mem.set_u8(eff1 + 0x11, 0);
        e.mem.set_u32(eff2 + 8, 7);
        e.mem.set_u8(eff2 + 0x11, 1);
        e.mem.set_u32(eff3 + 8, 9);
        let n3 = alloc_sentinel(e, 8);
        e.mem.set_u32(n3, eff3);
        e.mem.set_u32(n3 + 4, 0);
        let n2 = alloc_sentinel(e, 8);
        e.mem.set_u32(n2, eff2);
        e.mem.set_u32(n2 + 4, n3);
        let n1 = alloc_sentinel(e, 8);
        e.mem.set_u32(n1, if mode >= 6 { 0 } else { eff1 });
        e.mem.set_u32(n1 + 4, if mode == 7 { 0 } else { n2 });
        e.register_double(VT_FN, move |_, _| ref_obj.into_ret());
        e.register_double(VT_FN + 4, move |_, _| n1.into_ret());
        e.register_double(VT_FN + 8, move |_, _| u32::from(mode != 0).into_ret());
        e.register_double(VT_FN + 12, move |_, _| u32::from(mode != 2).into_ret());
        e.register_double(VT_FN + 16, |_, _| Ret::default());
        e.register_double(0x008d_6f30, move |_, _| {
            if mode == 3 { 0u32 } else { 0x6100 }.into_ret()
        });
        e.register_double(0x0054_5cb0, move |_, _| {
            if mode == 5 { 0u32 } else { 0x6200 }.into_ret()
        });
        e.register_double(0x0080_4560, move |e, a| {
            assert_eq!(a[0], eff1);
            if mode == 4 {
                e.mem.set_u32(n1 + 4, n3);
            }
            Ret::default()
        });
        e.register_double(0x0070_5cf0, move |_, a| u32::from(a[0] == eff2).into_ret());
        e.register_double(0x0082_51c0, |_, _| Ret::default());
        vec![this, 7]
    })
    .run()
    .assert_same();
}

#[test]
fn menu_topic_construct_destruct_responses_diff() {
    Diff::new(entry!(
        0x0083_db00,
        vats_camera::menu_topic_construct(
            Ptr<MenuTopic>,
            u32,
            u32,
            u32,
            u32,
            bool,
        ) -> Ptr<MenuTopic>
    ))
    .dispatch()
    .family_with_doubles(&engine_typed::ai::AI)
    .family_with_doubles(&engine_typed::cell_refs::CELL_REFS)
    .family_with_doubles(&engine_typed::extra_data::EXTRA_DATA)
    .family_with_doubles(&engine_typed::forms::FORMS)
    .family_with_doubles(&engine_typed::interface::INTERFACE)
    .family_with_doubles(&engine_typed::magic::MAGIC)
    .family_with_doubles(&engine_typed::multibound::MULTIBOUND)
    .family_with_doubles(&engine_typed::pathing::PATHING)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]),
        Input::Of(&[0, 1]), // use_refusal
    ])
    .setup(|e, c: &Case| {
        map_vats_globals(e);
        register_allocator_stubs(e, false);
        let mode = c.word(0);
        let this = alloc_sentinel(e, 0x30);
        let player = alloc_sentinel(e, 0x100);
        let vt_av = make_vtable(e, 0x20, &[(0x8, VT_FN)]);
        e.mem.set_u32(player + 0xa4, vt_av);
        e.mem.set_u32(0x011d_ea3c, player);
        let topic = alloc_sentinel(e, 0x60);
        let info = alloc_sentinel(e, 0x60);
        let choice_list = alloc_sentinel(e, 8);
        e.mem
            .set_u32(choice_list, if mode == 6 { 0 } else { 0x5555 });
        e.mem.set_u32(topic + 0xc, if mode == 2 { 0xfd } else { 0 });
        e.mem.set_u32(choice_list + 4, 0);
        e.register_double(VT_FN, move |_, _| {
            if mode == 1 { 3u32 } else { 10u32 }.into_ret()
        });
        e.register_double(0x0040_37b0, |e, a| {
            e.mem.set_u32(a[0], 0);
            e.mem.set_u32(a[0] + 4, 0);
            a[0].into_ret()
        });
        e.register_double(0x0096_a2d0, |e, a| {
            e.mem.set_u32(a[0], 0);
            e.mem.set_u32(a[0] + 4, 0);
            a[0].into_ret()
        });
        e.mem.set_u8(topic + 0x25, u8::from(mode == 0));
        e.mem.set_u8(info + 0x25, if mode == 2 { 0x10 } else { 0 });
        e.register_double(0x0061_9b40, move |_, _| u32::from(mode == 7).into_ret());

        // The refusal topic owns a two-info quest. Mode 4 returns a valid
        // match that is absent from that quest, so the scan falls through.
        let refusal_topic = alloc_sentinel(e, 0x48);
        let matching = alloc_sentinel(e, 0x60);
        let entry = alloc_sentinel(e, 0x34);
        let infos = alloc_sentinel(e, 8);
        e.mem.set_u8(refusal_topic + 0x25, 0);
        e.mem.set_u32(refusal_topic + 0x30, entry);
        e.mem.set_u32(refusal_topic + 0x34, 0);
        e.mem.set_u32(entry, 0x6300);
        e.mem.set_u32(entry + 8, infos);
        e.mem.set_u32(entry + 0x10, 2);
        e.mem.set_u32(infos, info);
        e.mem
            .set_u32(infos + 4, if mode == 4 { info } else { matching });
        e.register_double(0x005d_8a70, |_, a| (a[0] + 0x30).into_ret());
        e.register_double(0x0071_7e50, |_, a| (a[0] + 4).into_ret());
        e.register_double(0x0061_9f20, |e, a| {
            let buffer = e.mem.u32(a[0] + 8);
            e.mem.u32(buffer + a[1] * 4).into_ret()
        });
        e.register_double(0x0061_a2d0, move |_, _| {
            if mode == 6 { 0u32 } else { refusal_topic }.into_ret()
        });
        e.register_double(0x0061_a720, move |_, _| {
            if mode == 7 { 0u32 } else { matching }.into_ret()
        });

        e.register_double(0x006a_9540, |_, _| 0x6400u32.into_ret());
        e.register_double(0x0043_8470, |_, _| 1u32.into_ret());
        e.register_double(0x0046_10d0, |_, _| 0x6500u32.into_ret());
        e.register_double(0x0040_8da0, |_, _| 0x6600u32.into_ret());
        e.register_double(0x0040_37f0, |_, _| 1u32.into_ret());
        e.register_double(0x0040_37d0, |_, _| Ret::default());
        e.register_double(0x009e_32d0, move |_, _| {
            if mode == 7 { 0u32 } else { 0x6700 }.into_ret()
        });
        e.register_double(0x0041_3f40, move |_, _| choice_list.into_ret());
        e.register_double(0x0067_33e0, |_, _| 0x100u32.into_ret());
        e.register_double(0x0061_a310, move |_, _| topic.into_ret());
        e.register_double(0x0044_dee0, |e, a| {
            e.mem.set_u32(a[0], 0);
            a[0].into_ret()
        });
        e.register_double(0x0083_d280, |_, a| a[0].into_ret());
        e.register_double(0x0090_5820, |_, _| Ret::default());
        e.register_double(0x0061_cad0, |e, a| {
            e.mem.set_u32(a[0], 0);
            Ret::default()
        });
        // Setup fields read by dispatch::methods (0083de40, 0083de60, 0083dea0) and object_callbacks (0083d8b0).
        // Make topic + 0x34 and info + 0x28 valid pointers for 0083de40/dea0/de60.
        let s_buf = e.mem.alloc(8);
        e.mem.set_cstr(s_buf, b"Hi");
        e.mem.set_u32(topic + 0x34, s_buf);
        e.mem.set_u16(topic + 0x38, if mode == 1 { 2 } else { 0 });
        e.mem.set_u32(info + 0x28, s_buf);
        e.mem.set_u16(info + 0x2c, if mode == 2 { 2 } else { 0 });
        // 0061e760 (dispatch::forward::spellitem_forward) forwards to 0061e780.
        e.register_double(0x0061_e780, |_, _| Ret::default());
        // 0083d8b0 calls 004048e0 / 004037b0 / 004037f0; since base BSStringT is empty (0), 0083d8b0 just returns empty.
        e.register_double(0x0040_47f0, |_, _| Ret::default());
        e.register_double(0x0040_39c0, |_, _| Ret::default());

        vec![
            this,
            0x100,
            topic,
            if mode == 5 { 0 } else { info },
            0x200,
            c.word(1),
        ]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0083_dec0,
        vats_camera::menu_topic_destruct(Ptr<MenuTopic>)
    ))
    .dispatch()
    .family_with_doubles(&engine_typed::interface::INTERFACE)
    .family_with_doubles(&engine_typed::magic::MAGIC)
    .family_with_doubles(&engine_typed::scene::SCENE)
    .family_with_doubles(&engine_typed::sky::SKY)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c: &Case| {
        let this = alloc_sentinel(e, 0x30);
        e.mem.set_u8(this + 0x24, u8::from(c.word(0) == 1));
        let n2 = alloc_sentinel(e, 8);
        e.mem.set_u32(n2, 0x5200);
        e.mem.set_u32(n2 + 4, 0);
        e.mem
            .set_u32(this + 0xc, if c.word(0) == 2 { 0 } else { 0x5100 });
        e.mem.set_u32(this + 0x10, n2);
        e.register_double(0x0083_c720, |_, a| a[0].into_ret());
        e.register_double(0x0063_f7b0, |e, a| {
            let next = e.mem.u32(a[0] + 4);
            if next != 0 {
                let item = e.mem.u32(next);
                let after = e.mem.u32(next + 4);
                e.mem.set_u32(a[0], item);
                e.mem.set_u32(a[0] + 4, after);
            } else {
                e.mem.set_u32(a[0], 0);
                e.mem.set_u32(a[0] + 4, 0);
            }
            Ret::default()
        });
        e.register_double(0x0046_ffb0, |_, _| Ret::default());
        e.register_double(0x0040_37d0, |_, _| Ret::default());
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0083_df80,
        vats_camera::menu_topic_build_responses(Ptr<MenuTopic>, u32, u32, u32, u32)
    ))
    .dispatch()
    .family_with_doubles(&engine_typed::ai::AI)
    .family_with_doubles(&engine_typed::forms::FORMS)
    .family_with_doubles(&engine_typed::interface::INTERFACE)
    .family(&engine_typed::magic::MAGIC)
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1])])
    .setup(|e, c: &Case| {
        register_allocator_stubs(e, c.word(1) != 0);
        let this = alloc_sentinel(e, 0x30);
        e.mem.set_u32(this + 0x18, 0x4444);
        e.mem.set_u8(this + 0x24, c.word(0) as u8);
        // Build 3-node response data chain: node1 (len 3), node2 (len 0 -> skipped), node3 (len 4).
        let n3 = alloc_sentinel(e, 0x30);
        e.mem.set_u16(n3 + 0x1c, 4);
        e.mem.set_u32(n3 + 0x28, 0);
        let n2 = alloc_sentinel(e, 0x30);
        e.mem.set_u16(n2 + 0x1c, 0);
        e.mem.set_u32(n2 + 0x28, n3);
        let n1 = alloc_sentinel(e, 0x30);
        e.mem.set_u16(n1 + 0x1c, 3);
        e.mem.set_u32(n1 + 0x28, n2);
        e.register_double(0x0044_dee0, |e, a| {
            e.mem.set_u32(a[0], 0);
            a[0].into_ret()
        });
        // 0061e760 forwards to 0061e780.
        e.register_double(0x0061_e780, move |e, a| {
            e.mem.set_u32(a[1], n1);
            Ret::default()
        });
        e.register_double(0x0083_d280, |_, a| a[0].into_ret());
        e.register_double(0x0090_5820, |_, _| Ret::default());
        e.register_double(0x0061_cad0, |e, a| {
            e.mem.set_u32(a[0], 0);
            Ret::default()
        });
        vec![this, 1, 2, 3, 4]
    })
    .run()
    .assert_same();
}

#[test]
fn bs_simple_list_sort_and_save_helpers_diff() {
    Diff::new(entry!(
        0x0083_fd60,
        vats_camera::bs_simple_list_sort(Ptr, u32)
    ))
    .dispatch()
    .family(&engine_typed::interface::INTERFACE)
    .family(&engine_typed::scene::SCENE)
    .inputs(&[Input::Of(&[0, 1, 4]), Input::Of(&[0, 1])])
    .setup(|e, c: &Case| {
        register_allocator_stubs(e, c.word(1) != 0);
        let count = c.word(0);
        let head = alloc_sentinel(e, 8);
        if count == 0 {
            e.mem.set_u32(head, 0);
            e.mem.set_u32(head + 4, 0);
        } else {
            let mut next = 0u32;
            for k in (1..count).rev() {
                let n = alloc_sentinel(e, 8);
                e.mem.set_u32(n, 0x100 + k * 7);
                e.mem.set_u32(n + 4, next);
                next = n;
            }
            e.mem.set_u32(head, 0x100);
            e.mem.set_u32(head + 4, next);
        }
        e.register_double(0x005a_e380, move |_, _| count.into_ret());
        e.register_double(VT_FN, |_, a| (a[1] as i32 - a[0] as i32).into_ret());
        vec![head, VT_FN]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0084_fbe0,
        vats_camera::save_entry_compare_desc(Ptr, Ptr) -> i32
    ))
    .dispatch()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c: &Case| {
        let a = alloc_sentinel(e, 0x40);
        let b = alloc_sentinel(e, 0x40);
        let ((al, ah), (bl, bh)) = match c.word(0) {
            0 => ((10, 0x8000_0000), (10, 19)),
            1 => ((10, 19), (10, 20)),
            2 => ((0xffff_fff0, 20), (10, 20)),
            3 => ((10, 20), (25, 20)),
            _ => ((10, 20), (10, 20)),
        };
        e.mem.set_u32(a + 0x2c, al);
        e.mem.set_u32(a + 0x30, ah);
        e.mem.set_u32(b + 0x2c, bl);
        e.mem.set_u32(b + 0x30, bh);
        vec![a, b]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x0084_fc70, vats_camera::save_load_manager_init()))
        .dispatch()
        .family_with_doubles(&engine_typed::ai::AI)
        .family_with_doubles(&engine_typed::magic::MAGIC)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c: &Case| {
            map_vats_globals(e);
            e.map(0x011f_7000, 0x1000);
            register_allocator_stubs(e, c.word(0) == 2);
            let vt = make_vtable(e, 0x20, &[(0xc, VT_FN)]);
            e.mem.set_u32(0x011f_72e8, 1);
            e.mem.set_u32(0x011f_72a0, vt);
            let ans = c.word(0);
            e.register_double(VT_FN, move |e, _| {
                if ans == 2 {
                    assert_eq!(e.mem.u32(0x011d_e134), 0);
                    let replacement = alloc_sentinel(e, 0x38);
                    e.mem.set_u32(0x011d_e134, replacement);
                }
                ans.into_ret()
            });
            e.register_double(0x0040_37b0, |e, a| {
                e.mem.set_u32(a[0], 0);
                e.mem.set_u32(a[0] + 4, 0);
                a[0].into_ret()
            });
            e.register_double(0x008d_8040, |_, _| Ret::default());
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn name_batches_stop_at_five_and_reload_the_table_count() {
    let mut e = Engine::new();
    map_vats_globals(&mut e);
    let table = alloc_sentinel(&mut e, 0x20 + 7 * 0x44);
    e.mem.set_u32(table + 0x14, 7);
    for i in 0..7 {
        e.mem
            .set_cstr(table + 0x20 + i * 0x44, format!("Item{i}").as_bytes());
    }
    let calls = e.mem.alloc(4);
    e.mem.set_u32(calls, 0);
    e.register_double(VT_FN, move |e, a| {
        let n = e.mem.u32(calls);
        let expected = match n {
            0 => "Item0, Item1, Item2, Item3, Item4, ",
            1 => "Item5",
            _ => panic!("unexpected batch"),
        };
        for (i, byte) in expected.bytes().chain([0]).enumerate() {
            assert_eq!(e.mem.u8(a[0] + i as u32), byte);
        }
        e.mem.set_u32(table + 0x14, 6);
        e.mem.set_u32(calls, n + 1);
        Ret::default()
    });
    vats_camera::debug_table_list_names(&mut e, Ptr::new(table), VT_FN);
    assert_eq!(e.mem.u32(calls), 2);
}
