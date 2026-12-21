//! Differential tests for `forms::unplaced_a_005::inventory` (13 functions: `00574900`..`00575590`).

use super::alloc_filled;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::forms::unplaced_a_005::inventory;
use engine_typed::forms::FORMS;
use engine_typed::{
    ai, ai_queries, cell_refs, crt, dispatch, draw, extra_data, interface, refr_3d, scene, scripts,
    sky,
};

const PLAYER_GLOBAL: u32 = 0x011d_ea3c;
const BGS_SAVE_LOAD_GAME: u32 = 0x011d_df38;
const DATA_HANDLER_GLOBAL: u32 = 0x011c_3f2c;
const SAVE_LOAD_GAME_GLOBAL: u32 = 0x011d_e45c;

#[test]
fn ref_byte_at_81() {
    Diff::new(entry!(0x0057_4900, inventory::ref_byte_at_81(Ptr) -> u8))
        .family(&FORMS)
        .inputs(&[Input::Of(&[0, 1, 0x7f, 0x80, 0xff])])
        .setup(|e, case| {
            let this = alloc_filled(e, 0x90);
            e.mem.set_u8(this + 0x81, case.word(0) as u8);
            vec![this]
        })
        .run()
        .assert_same();
}

// A non-actor with existing changes. Only the extra-data lookup supplies the changes pointer.
fn container_reference(e: &mut Engine) -> u32 {
    let this = alloc_filled(e, 0x60);
    let table = alloc_filled(e, 0x104);
    e.mem.set_u32(this, table);
    e.mem.set_u32(table + 0xfc, 0x0077_41fc);
    e.register_double(0x0077_41fc, |_, _| 0u32.into_ret());
    this
}

#[test]
fn simple_container_queries() {
    Diff::new(entry!(
        0x0057_5400,
        inventory::ref_is_wearing_object(Ptr, Ptr) -> bool
    ))
    .family_with_doubles(&FORMS)
    .family_with_doubles(&cell_refs::CELL_REFS)
    .family(&scripts::SCRIPTS)
    .family_with_doubles(&extra_data::EXTRA_DATA)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let mode = case.word(0);
        let this = container_reference(e);
        let item = alloc_filled(e, 0x20);
        let changes = alloc_filled(e, 0x20);
        e.register_double(0x0055_d310, move |_, _| u32::from(mode != 0).into_ret());
        e.register_double(0x0041_8520, move |_, _| changes.into_ret());
        e.register_double(0x004b_fda0, move |_, _| u32::from(mode == 2).into_ret());
        vec![this, item]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0057_5450,
        inventory::ref_has_item_by_form_id(Ptr, u32) -> u8
    ))
    .family_with_doubles(&FORMS)
    .family_with_doubles(&cell_refs::CELL_REFS)
    .family(&scripts::SCRIPTS)
    .family_with_doubles(&extra_data::EXTRA_DATA)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let mode = case.word(0);
        let this = container_reference(e);
        let changes = alloc_filled(e, 0x20);
        e.register_double(0x0055_d310, move |_, _| u32::from(mode != 0).into_ret());
        e.register_double(0x0041_8520, move |_, _| changes.into_ret());
        e.register_double(0x004c_fe20, move |_, _| u32::from(mode == 2).into_ret());
        vec![this, 0x0001_2345]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0057_5330,
        inventory::ref_remove_item_by_type(Ptr, u32, u8, u32)
    ))
    .family_with_doubles(&FORMS)
    .family_with_doubles(&cell_refs::CELL_REFS)
    .family(&scripts::SCRIPTS)
    .family_with_doubles(&extra_data::EXTRA_DATA)
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        let has = case.word(0);
        let this = container_reference(e);
        let changes = alloc_filled(e, 0x20);
        e.register_double(0x0055_d310, move |_, _| has.into_ret());
        e.register_double(0x0041_8520, move |_, _| changes.into_ret());
        e.register_double(0x004c_6d40, |_, _| Ret::default());
        vec![this, 0x28, case.word(1), 5]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0057_54a0,
        inventory::ref_get_inventory_stack(Ptr, u32, u8) -> u32
    ))
    .family_with_doubles(&FORMS)
    .family_with_doubles(&cell_refs::CELL_REFS)
    .family(&scripts::SCRIPTS)
    .family_with_doubles(&extra_data::EXTRA_DATA)
    .family_with_doubles(&interface::INTERFACE)
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        let has = case.word(0);
        let use_handler = case.word(1);
        let this = container_reference(e);
        let handler = alloc_filled(e, 0x20);
        e.map(DATA_HANDLER_GLOBAL & !0xfff, 0x1000);
        e.set_global(DATA_HANDLER_GLOBAL, handler);
        e.register_double(0x0055_d310, move |_, _| has.into_ret());
        e.register_double(0x0041_8520, |_, _| 0x0500_0000u32.into_ret());
        e.register_double(0x0074_0960, |_, _| 0x0500_1000u32.into_ret());
        e.register_double(0x004c_94f0, |_, a| (a[0].wrapping_add(a[1])).into_ret());
        vec![this, 3, use_handler]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0057_5510,
        inventory::ref_start_fast_inventory_iter(Ptr, u8, Ptr, Ptr)
    ))
    .family_with_doubles(&FORMS)
    .family_with_doubles(&cell_refs::CELL_REFS)
    .family(&scripts::SCRIPTS)
    .family_with_doubles(&extra_data::EXTRA_DATA)
    .family_with_doubles(&interface::INTERFACE)
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        let has = case.word(0);
        let use_handler = case.word(1);
        let this = container_reference(e);
        let iter_out = alloc_filled(e, 4);
        let changes_out = alloc_filled(e, 4);
        let handler = alloc_filled(e, 0x20);
        e.map(DATA_HANDLER_GLOBAL & !0xfff, 0x1000);
        e.set_global(DATA_HANDLER_GLOBAL, handler);
        e.register_double(0x0055_d310, move |_, _| has.into_ret());
        e.register_double(0x0041_8520, |_, _| 0x0510_0000u32.into_ret());
        e.register_double(0x0074_0960, |_, _| 0x0510_1000u32.into_ret());
        e.register_double(0x004c_a200, |_, a| (a[0] ^ 0x1234).into_ret());
        vec![this, use_handler, iter_out, changes_out]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0057_5590,
        inventory::ref_visible_stack_count_minus_one(Ptr, u8, u8) -> i32
    ))
    .family_with_doubles(&FORMS)
    .family_with_doubles(&cell_refs::CELL_REFS)
    .family(&scripts::SCRIPTS)
    .family_with_doubles(&extra_data::EXTRA_DATA)
    .family_with_doubles(&interface::INTERFACE)
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        let has = case.word(0);
        let use_handler = case.word(1);
        let this = container_reference(e);
        let handler = alloc_filled(e, 0x20);
        e.map(DATA_HANDLER_GLOBAL & !0xfff, 0x1000);
        e.set_global(DATA_HANDLER_GLOBAL, handler);
        e.register_double(0x0055_d310, move |_, _| has.into_ret());
        e.register_double(0x0041_8520, |_, _| 0x0520_0000u32.into_ret());
        e.register_double(0x0074_0960, |_, _| 0x0520_1000u32.into_ret());
        e.register_double(0x004c_8fd0, |_, a| (a[1] + 7).into_ret());
        vec![this, use_handler, case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn ref_equip_unequip_and_add_item() {
    Diff::new(entry!(
        0x0057_4a80,
        inventory::ref_equip_item(Ptr, u32, u32, u32, u32) -> bool
    ))
    .family_with_doubles(&FORMS)
    .family_with_doubles(&cell_refs::CELL_REFS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let mode = case.word(0);
        let this = alloc_filled(e, 0x40);
        e.map(PLAYER_GLOBAL & !0xfff, 0x1000);
        e.set_global(PLAYER_GLOBAL, if mode == 2 { this } else { this + 0x100 });
        e.register_double(0x0055_d310, move |_, _| u32::from(mode != 0).into_ret());
        e.register_double(0x004b_f220, |_, _| 0x0530_0000u32.into_ret());
        e.register_double(0x005f_5950, |_, _| Ret::default());
        e.register_double(0x005a_c750, |_, _| Ret::default());
        e.register_double(0x004b_ffe0, |_, _| Ret::default());
        vec![this, 0x0500_0010, 3, 0x0500_0020, 0]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0057_5380,
        inventory::ref_unequip_item(Ptr, u32, u32, u32) -> u8
    ))
    .family_with_doubles(&FORMS)
    .family_with_doubles(&cell_refs::CELL_REFS)
    .family_with_doubles(&draw::DRAW)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let mode = case.word(0);
        let this = alloc_filled(e, 0x40);
        e.map(SAVE_LOAD_GAME_GLOBAL & !0xfff, 0x1000);
        e.set_global(SAVE_LOAD_GAME_GLOBAL, 0x0540_0000u32);
        e.register_double(0x0055_d310, move |_, _| u32::from(mode != 0).into_ret());
        e.register_double(0x004b_f220, |_, _| 0x0540_1000u32.into_ret());
        e.register_double(0x0047_c850, move |_, _| u32::from(mode == 2).into_ret());
        e.register_double(0x005a_c750, |_, _| Ret::default());
        e.register_double(0x004c_0cf0, |e, a| {
            e.mem.set_u8(a[1], 0);
            1u32.into_ret()
        });
        vec![this, 0x0500_0030, 2, 0x0500_0040]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0057_4fa0,
        inventory::ref_add_item(Ptr, Ptr, u32, u32)
    ))
    .family_with_doubles(&FORMS)
    .family(&leaf::LEAVES)
    .family_with_doubles(&cell_refs::CELL_REFS)
    .family_with_doubles(&ai_queries::AI_QUERIES)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        let mode = case.word(0);
        let this = alloc_filled(e, 0x60);
        let item = alloc_filled(e, 0x40);
        let vt = e.mem.alloc(0x120);
        e.mem.set_u32(this, vt);
        e.mem.set_u32(vt + 0x100, 0x0077_3100);
        e.register_double(0x0077_3100, move |_, _| u32::from(mode == 3).into_ret());
        e.mem.set_u32(this + 8, if mode == 3 { 0x800 } else { 0 });
        e.map(PLAYER_GLOBAL & !0xfff, 0x1000);
        e.set_global(PLAYER_GLOBAL, if mode == 2 { this } else { this + 0x200 });
        e.register_double(0x0055_d310, move |_, _| u32::from(mode != 0).into_ret());
        e.register_double(0x008d_6f30, move |_, _| {
            if mode == 4 { 0 } else { 0x0550_0000 }.into_ret()
        });
        e.register_double(0x0048_26d0, |_, _| 0x0550_0100u32.into_ret());
        e.register_double(0x0056_56d0, |_, _| 0u32.into_ret());
        e.register_double(0x0054_5560, |_, _| Ret::default());
        e.register_double(0x005f_5950, |_, _| Ret::default());
        e.register_double(0x005a_c750, |_, _| Ret::default());
        e.register_double(0x004b_f220, |_, _| 0x0550_0200u32.into_ret());
        e.register_double(0x004c_29a0, |_, _| Ret::default());
        vec![this, item, 0x0550_0300, 4]
    })
    .run()
    .assert_same();
}

#[test]
fn ref_reset_inventory_exercises_all_branches_and_dropped_loop() {
    Diff::new(entry!(0x0057_4920, inventory::ref_reset_inventory(Ptr, u8)))
        .family_with_doubles(&FORMS)
        .family(&leaf::LEAVES)
        .family_with_doubles(&cell_refs::CELL_REFS)
        .family(&scripts::SCRIPTS)
        .family_with_doubles(&extra_data::EXTRA_DATA)
        .family_with_doubles(&ai::AI)
        .family_with_doubles(&refr_3d::REFR_3D)
        .family_with_doubles(&sky::SKY)
        .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case| {
            let keep = case.word(0);
            let mode = case.word(1);
            let this = alloc_filled(e, 0x80);
            let vt = e.mem.alloc(0x180);
            e.mem.set_u32(this, vt);
            e.mem.set_u32(vt + 0x100, 0x0077_4100);
            e.register_double(0x0077_4100, move |_, _| u32::from(mode != 4).into_ret());
            e.map(BGS_SAVE_LOAD_GAME & !0xfff, 0x1000);
            e.set_global(BGS_SAVE_LOAD_GAME, 0x0560_0000u32);
            e.register_double(0x0042_ce10, move |_, _| u32::from(mode == 1).into_ret());
            e.register_double(0x0057_7de0, move |_, _| u32::from(mode == 2).into_ret());
            e.register_double(0x0055_d310, move |_, _| u32::from(mode != 0).into_ret());
            e.register_double(0x004b_f220, |_, _| 0x0560_0100u32.into_ret());
            e.register_double(0x004d_17a0, |_, _| Ret::default());
            e.register_double(0x0041_aeb0, |_, _| Ret::default());
            e.register_double(0x008a_dc50, |_, _| Ret::default());
            e.register_double(0x004d_1440, |_, _| Ret::default());
            e.register_double(0x004d_1610, |_, _| Ret::default());
            e.register_double(0x004d_1960, |_, _| Ret::default());
            e.register_double(0x0042_cde0, move |_, _| u32::from(mode == 3).into_ret());

            // Non-empty 2-item dropped list so the loop executes twice!
            let item_vt = e.mem.alloc(0x180);
            e.mem.set_u32(item_vt + 0x160, 0x0077_4160);
            let item1 = alloc_filled(e, 0x60);
            let item2 = alloc_filled(e, 0x60);
            e.mem.set_u32(item1, item_vt);
            e.mem.set_u32(item2, item_vt);
            e.register_double(0x0077_4160, move |_, a| u32::from(a[0] == item2).into_ret());

            let node2 = alloc_filled(e, 8);
            e.mem.set_u32(node2, item2);
            e.mem.set_u32(node2 + 4, 0);
            let head = alloc_filled(e, 8);
            e.mem.set_u32(head, item1);
            e.mem.set_u32(head + 4, node2);

            e.register_double(0x0041_df90, move |_, _| {
                if mode == 1 { 0 } else { head }.into_ret()
            });
            e.register_double(0x0041_de40, |_, _| Ret::default());
            e.register_double(0x0057_2270, |_, _| Ret::default());
            // Pop first node mutates list head in place so the loop terminates cleanly.
            e.register_double(0x0063_f7b0, |e, a| {
                let next = e.mem.u32(a[0] + 4);
                if next != 0 {
                    let next_item = e.mem.u32(next);
                    let next_next = e.mem.u32(next + 4);
                    e.mem.set_u32(a[0], next_item);
                    e.mem.set_u32(a[0] + 4, next_next);
                } else {
                    e.mem.set_u32(a[0], 0);
                    e.mem.set_u32(a[0] + 4, 0);
                }
                Ret::default()
            });
            vec![this, keep]
        })
        .run()
        .assert_same();
}

#[test]
fn ref_pick_up_item_exercises_plain_merge_and_scripted_ammo_paths() {
    Diff::new(entry!(
        0x0057_4b30,
        inventory::ref_pick_up_item(Ptr, Ptr, u32, u8, u8)
    ))
    .family_with_doubles(&FORMS)
    .family(&leaf::LEAVES)
    .family_with_doubles(&cell_refs::CELL_REFS)
    .family_with_doubles(&ai_queries::AI_QUERIES)
    .family_with_doubles(&scripts::SCRIPTS)
    .family_with_doubles(&dispatch::DISPATCH)
    .family_with_doubles(&crt::CRT)
    .family_with_doubles(&scene::SCENE)
    .family_with_doubles(&extra_data::EXTRA_DATA)
    .inputs(&[Input::Of(&[
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14,
    ])])
    .setup(|e, case| {
        let scenario = case.word(0);
        let mode = match scenario {
            6..=8 => 2,   // missing change, node, or node value
            9..=11 => 4,  // missing list, temporary reference, or script already present
            12..=14 => 5, // no weapon, no ammo, or empty ammo part
            _ => scenario,
        };
        let this = alloc_filled(e, 0x80);
        let item = alloc_filled(e, 0x160);
        let vt_this = e.mem.alloc(0x120);
        e.mem.set_u32(this, vt_this);
        e.mem.set_u32(vt_this + 0x100, 0x0077_5100);
        e.register_double(0x0077_5100, move |_, _| u32::from(mode == 4).into_ret());

        let vt_item = e.mem.alloc(0x240);
        e.mem.set_u32(item, vt_item);
        e.mem.set_u32(vt_item + 0x224, 0x0077_5224);
        e.mem.set_u32(vt_item + 0x48, 0x0077_5048);
        e.register_double(0x0077_5224, move |_, _| u32::from(mode >= 2).into_ret());
        e.register_double(0x0077_5048, |_, _| Ret::default());

        let temp_vt = e.mem.alloc(0x20);
        e.mem.set_u32(temp_vt + 0x10, 0x0077_5010);
        e.register_double(0x0077_5010, |_, _| Ret::default());

        e.map(PLAYER_GLOBAL & !0xfff, 0x1000);
        e.set_global(PLAYER_GLOBAL, if mode == 1 { this } else { this + 0x300 });
        e.mem.set_u32(item + 0x20, 0x0570_0001);

        e.register_double(0x0055_d310, move |_, _| u32::from(mode != 0).into_ret());
        e.register_double(0x008d_6f30, |_, _| 0x0570_0010u32.into_ret());
        e.register_double(0x0056_56d0, move |_, a| u32::from(a[0] == item).into_ret());
        e.register_double(0x0054_5560, |_, _| Ret::default());
        e.register_double(0x005f_5950, |_, _| Ret::default());
        e.register_double(0x005a_c750, |_, _| Ret::default());
        e.register_double(0x004b_f220, |_, _| 0x0570_0020u32.into_ret());

        // Mode 2: merge item-change branch
        let change_node = alloc_filled(e, 8);
        e.mem
            .set_u32(change_node, if scenario == 8 { 0 } else { 0x0570_0030 });
        e.register_double(0x009d_9f00, move |_, _| {
            if mode == 2 { 0x0570_0040 } else { 0 }.into_ret()
        });
        e.register_double(0x0040_1000, move |e, a| {
            let fail = matches!((scenario, a[0]), (6, 0xc) | (9, 0x20) | (10, 0x68));
            if fail { 0u32 } else { alloc_filled(e, a[0]) }.into_ret()
        });
        e.register_double(0x004b_c650, move |e, a| {
            e.mem
                .set_u32(a[0], if scenario == 7 { 0 } else { change_node });
            a[0].into_ret()
        });
        e.register_double(0x004c_3380, |_, _| Ret::default());

        // Modes 3, 4, 5: weapon/ammo extraction branches
        let weapon = alloc_filled(e, 0x100);
        let part = alloc_filled(e, 0xc0);
        e.mem
            .set_u32(part + 0xa0, if scenario == 14 { 0 } else { 0x0570_0050 });
        e.register_double(0x0047_6c90, move |_, _| {
            if mode >= 3 && scenario != 12 {
                weapon
            } else {
                0
            }
            .into_ret()
        });
        e.register_double(0x0052_5a90, move |_, _| {
            if mode == 3 || scenario == 14 { part } else { 0 }.into_ret()
        });
        e.register_double(0x004c_0bf0, move |_, _| u32::from(mode == 3).into_ret());
        e.register_double(0x0052_5980, move |_, _| {
            if scenario == 13 { 0u32 } else { 0x0570_0060 }.into_ret()
        });
        e.register_double(0x0048_26d0, move |_, _| {
            if mode == 4 { 0x0570_0070 } else { 0 }.into_ret()
        });
        e.register_double(0x0041_0360, |_, a| a[0].into_ret());
        e.register_double(0x0041_9ad0, |_, _| Ret::default());
        e.register_double(0x0041_8800, move |_, _| {
            u32::from(scenario == 11).into_ret()
        });
        e.register_double(0x0041_9ed0, |_, _| Ret::default());
        e.register_double(0x005a_bf60, |_, _| 0x0570_0080u32.into_ret());
        e.register_double(0x0041_9f80, |_, _| Ret::default());
        e.register_double(0x0055_a2f0, move |e, a| {
            e.mem.set_u32(a[0], temp_vt);
            a[0].into_ret()
        });
        e.register_double(0x0048_4490, |_, _| Ret::default());
        e.register_double(0x0041_8830, |_, _| 0x0570_0090u32.into_ret());
        e.register_double(0x005a_c1e0, |_, _| Ret::default());
        e.register_double(0x004c_29a0, |_, _| Ret::default());
        e.register_double(0x004c_1c90, |_, _| Ret::default());
        e.register_double(0x0056_53d0, move |_, _| {
            u32::from(mode == 1 || mode == 5).into_ret()
        });
        e.register_double(0x0041_c7f0, |_, _| Ret::default());
        vec![this, item, 3, 1, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn ref_remove_item_exercises_seam_rockit_reequip_and_cell_remove() {
    Diff::new(entry!(
        0x0057_50a0,
        inventory::ref_remove_item(Ptr, Ptr, u32, u32, u8, u8, u32, u32, u32, u8, u8) -> u32
    ))
    .family_with_doubles(&FORMS)
    .family(&leaf::LEAVES)
    .family_with_doubles(&cell_refs::CELL_REFS)
    .family_with_doubles(&ai_queries::AI_QUERIES)
    .family(&dispatch::DISPATCH)
    .family_with_doubles(&ai::AI)
    .family_with_doubles(&interface::INTERFACE)
    .inputs(&[Input::Of(&[
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17,
    ])])
    .setup(|e, case| {
        let mode = case.word(0);
        let this = alloc_filled(e, 0x80);
        let item = if mode == 0 { 0 } else { alloc_filled(e, 0xc0) };
        if item != 0 {
            e.mem.set_u8(item + 4, if mode == 5 { 0x22 } else { 0x28 });
        }
        let vt = e.mem.alloc(0x3e0);
        e.mem.set_u32(this, vt);
        e.mem.set_u32(vt + 0x100, 0x0077_6100);
        e.mem.set_u32(vt + 0x360, 0x0077_6360);
        e.mem.set_u32(vt + 0x22c, 0x0077_622c);
        e.mem.set_u32(vt + 0x3bc, 0x0077_63bc);

        let proc_obj = alloc_filled(e, 0x20);
        let proc_vt = e.mem.alloc(0x1a0);
        e.mem.set_u32(proc_obj, proc_vt);
        e.mem.set_u32(proc_vt + 0x17c, 0x0077_617c);
        e.mem
            .set_u32(this + 0x68, if mode == 6 { 0 } else { proc_obj });

        let equip_entry = alloc_filled(e, 0x10);
        e.mem.set_u32(equip_entry + 8, 0x0580_0055);

        let is_actor = (3..=15).contains(&mode);
        e.register_double(0x0077_6100, move |_, _| u32::from(is_actor).into_ret());
        e.register_double(0x0077_6360, move |_, _| {
            u32::from(matches!(mode, 3 | 5 | 7 | 8)).into_ret()
        });
        e.register_double(0x0077_622c, move |_, _| u32::from(mode == 9).into_ret());
        e.register_double(0x0077_63bc, move |_, _| {
            if mode == 10 { 0 } else { equip_entry }.into_ret()
        });
        e.register_double(0x0077_617c, |_, _| Ret::default());

        e.map(PLAYER_GLOBAL & !0xfff, 0x1000);
        e.set_global(PLAYER_GLOBAL, if mode == 11 { this } else { this + 0x400 });

        e.register_double(0x0055_d310, move |_, _| u32::from(mode != 1).into_ret());
        e.register_double(0x008d_6f30, move |_, _| {
            if mode == 16 { 0u32 } else { 0x0580_0010 }.into_ret()
        });
        let first_check = std::rc::Rc::new(std::cell::Cell::new(true));
        e.register_double(0x0056_56d0, move |_, _| {
            let v = first_check.get();
            first_check.set(false);
            u32::from(v || mode == 17).into_ret()
        });
        e.register_double(0x005a_c750, |_, _| Ret::default());
        e.register_double(0x004b_f220, |_, _| 0x0580_0020u32.into_ret());
        e.register_double(0x004c_37d0, |_, _| 0x0580_0099u32.into_ret());
        e.register_double(0x0047_4a80, move |_, _| u32::from(mode != 7).into_ret());
        e.register_double(0x0057_5610, move |_, _| u32::from(mode == 8).into_ret());
        e.register_double(0x0096_91d0, |_, _| Ret::default());
        e.register_double(0x0070_5020, move |_, _| u32::from(mode == 12).into_ret());
        e.register_double(0x0070_5000, move |_, _| u32::from(mode == 13).into_ret());
        e.register_double(0x0049_3bb0, move |_, _| u32::from(mode == 14).into_ret());
        e.register_double(0x0070_2360, move |_, _| {
            u32::from(matches!(mode, 4 | 15)).into_ret()
        });
        e.register_double(0x0056_6950, move |_, _| u32::from(mode == 4).into_ret());
        e.register_double(0x0088_c830, |_, _| Ret::default());
        e.register_double(0x0088_c650, |_, _| Ret::default());
        e.register_double(0x0054_5590, |_, _| Ret::default());

        vec![this, item, 0x0580_0030, 2, 1, 0, 0x0580_0040, 0, 0, 1, 0]
    })
    .run()
    .assert_same();
}
