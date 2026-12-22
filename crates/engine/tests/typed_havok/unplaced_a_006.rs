//! Differential tests for `unplaced-a-006`'s 48 Havok listener, proxy, area-bound, water-zone
//! and blend-setting functions (`0061f460` through `00633000`).

use engine_core::extend::{jip_patches, Owner, SiteSlot};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::ai::AI;
use engine_typed::ai_queries::AI_QUERIES;
use engine_typed::cell_refs::CELL_REFS;
use engine_typed::crt::CRT;
use engine_typed::dispatch::DISPATCH;
use engine_typed::draw::DRAW;
use engine_typed::draw_f::DRAW_F;
use engine_typed::env::ENV;
use engine_typed::extra_data::EXTRA_DATA;
use engine_typed::forms::FORMS;
use engine_typed::game_update::GAME_UPDATE;
use engine_typed::havok::{unplaced_a_006, HAVOK};
use engine_typed::magic::MAGIC;
use engine_typed::multibound::MULTIBOUND;
use engine_typed::nimain::NIMAIN;
use engine_typed::pathing::PATHING;
use engine_typed::save::SAVE;
use engine_typed::scene::SCENE;
use engine_typed::scripts::SCRIPTS;

#[path = "../unplaced_a_006/fixtures.rs"]
mod fixtures;
use fixtures::{alloc_sentinel, make_log, push_log};

#[path = "../unplaced_a_006/floats.rs"]
mod floats;
use floats::{FLOAT_BITS, ROUNDING_BY_THREAD};

const SET_FROM_HK: u32 = 0x004a_3f10;
const PROXY_HOLDER: u32 = 0x0062_1a90;
const PROXY_CELL_HANDLE: u32 = 0x0062_1ad0;
const CONTROLLER_READ_FLOAT: u32 = 0x0062_1b00;
const CONTROLLER_WRITE_FLOAT: u32 = 0x0062_1b20;
const STACK_TRANSFORM_CONSTRUCT: u32 = 0x0056_ded0;
const ISLAND_DELETING_DTOR: u32 = 0x0062_4190;
const AREA_LIST_TEARDOWN: u32 = 0x0043_8af0;
const STORE_CONTAINMENT_FLAG: u32 = 0x0062_2570;
const FIND_COLLIDABLE_REF: u32 = 0x0062_b4e0;
const REFERENCE_SET_POSITION: u32 = 0x0056_10f0;
const LOOKUP_WATER_FOR_REFERENCE: u32 = 0x004e_59f0;
const WATER_ZONE_FIND: u32 = 0x0062_fe80;
const WATER_ZONE_REMOVE: u32 = 0x0062_05e0;
const WATER_PAIR_TAKE_BACK: u32 = 0x0062_fc70;
const HISTORY_NODE_CONSTRUCT: u32 = 0x0063_17f0;
const BLEND_SETTING_COLLECTION: u32 = 0x0063_2e20;

const PLAYER_PROCESS_GLOBAL: u32 = 0x011d_ea3c;
const CAMERA_DISTANCE_SETTING: u32 = 0x011c_c188;
const ACTIVE_ISLAND_COUNTER: u32 = 0x011f_942c;
const ASH_PILE_FORM_A: u32 = 0x011c_a27c;
const ASH_PILE_FORM_B: u32 = 0x011c_a280;
const LOWEST_FLOAT_GLOBAL: u32 = 0x0104_e148;
const HIGHEST_FLOAT_GLOBAL: u32 = 0x0104_da48;
const SMALL_Z_BUMP_GLOBAL: u32 = 0x0101_3ea4;
const TES_SINGLETON_GLOBAL: u32 = 0x011d_ea10;

const VT_BASE: u32 = 0x00fe_9000;

fn map_bound_constants(e: &mut Engine, lowest_bits: u32, highest_bits: u32, z_bump_bits: u32) {
    e.map(LOWEST_FLOAT_GLOBAL, 4);
    e.map(HIGHEST_FLOAT_GLOBAL, 4);
    e.map(SMALL_Z_BUMP_GLOBAL, 4);
    e.set_global(LOWEST_FLOAT_GLOBAL, lowest_bits);
    e.set_global(HIGHEST_FLOAT_GLOBAL, highest_bits);
    e.set_global(SMALL_Z_BUMP_GLOBAL, z_bump_bits);
}

#[test]
fn acoustic_space_listener_construct_initializes_listener_and_map() {
    Diff::new(entry!(
        0x0061_f460,
        unplaced_a_006::acoustic_space_listener_construct(Ptr) -> Ptr
    ))
    .family_with_doubles(&HAVOK)
    .family_with_doubles(&DISPATCH)
    .setup(|e, _| {
        let log = make_log(e);
        let this = alloc_sentinel(e, 0x40);
        e.register_double(0x004e_e810, move |e, a| {
            push_log(e, log, 0xe810, a[0], 0);
            e.mem.set_u32(a[0], 0);
            e.mem.set_u32(a[0] + 4, 0);
            a[0].into_ret()
        });
        e.register_double(0x0061_fa10, move |e, a| {
            push_log(e, log, 0xfa10, a[0], a[1]);
            e.mem.set_u32(a[0], a[1]);
            a[0].into_ret()
        });
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn bhk_entity_listener_construct_sets_vtable_owner_and_flag() {
    Diff::new(entry!(
        0x0061_f4d0,
        unplaced_a_006::bhk_entity_listener_construct(Ptr, u32) -> Ptr
    ))
    .family_with_doubles(&HAVOK)
    .family_with_doubles(&DISPATCH)
    .inputs(&[Input::Of(&[0, 0x1234_5678, 0xffff_ffff])])
    .setup(|e, case| {
        let log = make_log(e);
        let this = alloc_sentinel(e, 0x20);
        e.register_double(0x004e_e810, move |e, a| {
            push_log(e, log, 0xe810, a[0], 0);
            e.mem.set_u32(a[0], 0);
            e.mem.set_u32(a[0] + 4, 0);
            a[0].into_ret()
        });
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn bhk_entity_listener_deleting_destruct_respects_delete_bit() {
    Diff::new(entry!(
        0x0061_f550,
        unplaced_a_006::bhk_entity_listener_deleting_destruct(Ptr, u32) -> Ptr
    ))
    .family_with_doubles(&HAVOK)
    .family_with_doubles(&CELL_REFS)
    .family_with_doubles(&DRAW_F)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        let log = make_log(e);
        let this = alloc_sentinel(e, 0x20);
        e.register_double(0x0055_45f0, move |e, a| {
            push_log(e, log, 0x45f0, a[0], 0);
            Ret::default()
        });
        e.register_double(0x0040_1030, move |e, a| {
            push_log(e, log, 0x1030, a[0], 0);
            Ret::default()
        });
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp_entity_listener_construct_writes_vtable() {
    Diff::new(entry!(
        0x0061_f580,
        unplaced_a_006::hkp_entity_listener_construct(Ptr) -> Ptr
    ))
    .family_with_doubles(&HAVOK)
    .setup(|e, _| vec![alloc_sentinel(e, 0x10)])
    .run()
    .assert_same();
}

#[test]
fn bhk_world_from_hk_world_handles_null_and_nonnull() {
    Diff::new(entry!(
        0x0062_1480,
        unplaced_a_006::bhk_world_from_hk_world(Ptr) -> u32
    ))
    .family_with_doubles(&HAVOK)
    .family(&AI)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let world = if case.word(0) == 0 {
            0
        } else {
            let w = alloc_sentinel(e, 0x354);
            e.mem.set_u32(w + 0x350, 0x4567_89ab);
            w
        };
        vec![world]
    })
    .run()
    .assert_same();
}

#[test]
fn character_proxy_point_query_covers_camera_x87_and_dispatch_paths() {
    Diff::new(entry!(
        0x0062_14d0,
        unplaced_a_006::character_proxy_point_query(u32, u32, u32, u32, u32) -> bool
    ))
    .family_with_doubles(&HAVOK)
    .family(&leaf::LEAVES)
    .control_words(ROUNDING_BY_THREAD)
    .family_with_doubles(&AI)
    .family_with_doubles(&CELL_REFS)
    .family_with_doubles(&CRT)
    .family_with_doubles(&DISPATCH)
    .family_with_doubles(&DRAW)
    .family_with_doubles(&FORMS)
    .family_with_doubles(&GAME_UPDATE)
    .family_with_doubles(&MAGIC)
    .family_with_doubles(&PATHING)
    .family_with_doubles(&SAVE)
    .family_with_doubles(&SCENE)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9]),
        Input::Of(&[0x3fb0_0000, 0x3ea0_0000, 0x3e2a_aaab, 0x7f80_0001]),
    ])
    .setup(|e, case| {
        let s = case.word(0);
        let f_arg = case.word(1);
        let log = make_log(e);
        e.map(PLAYER_PROCESS_GLOBAL, 4);
        e.map(CAMERA_DISTANCE_SETTING, 8);
        e.mem.set_f32(CAMERA_DISTANCE_SETTING + 4, 12.375);

        let process = alloc_sentinel(e, 0x80);
        let player_obj = alloc_sentinel(e, 0x20);
        let player_vt = alloc_sentinel(e, 0x700);
        let f6d4 = VT_BASE + 0x10;
        e.mem.set_u32(player_vt + 0x6d4, f6d4);
        e.mem.set_u32(player_obj, player_vt);
        e.mem
            .set_u32(process + 0x68, if s == 8 { 0 } else { player_obj });
        e.set_global(PLAYER_PROCESS_GLOBAL, if s == 0 { 0 } else { process });

        let target_node = alloc_sentinel(e, 0x20);
        e.register_double(f6d4, move |_, _| {
            if s == 9 { 0 } else { target_node }.into_ret()
        });

        let this = alloc_sentinel(e, 0x20);
        let member0 = alloc_sentinel(e, 0x20);
        let member1 = alloc_sentinel(e, 0x20);
        e.mem.set_u32(this, member0);
        e.mem.set_u32(this + 4, member1);

        let subject = alloc_sentinel(e, 0x20);
        let position = alloc_sentinel(e, 0x10);
        e.mem.set_f32(position, 1.375);
        e.mem.set_f32(position + 4, -2.625);
        e.mem.set_f32(position + 8, 5.1875);

        let proxy_vt = alloc_sentinel(e, 0xa0);
        let f94 = VT_BASE + 0x14;
        e.mem.set_u32(proxy_vt + 0x94, f94);
        let proxy_obj = alloc_sentinel(e, 0x20);
        e.mem.set_u32(proxy_obj, proxy_vt);
        e.register_double(f94, move |_, _| 0x5555u32.into_ret());

        let dispatch_fn = VT_BASE + 0x18;
        e.register_double(dispatch_fn, move |e, a| {
            push_log(e, log, 0xd150, a[0], a[1]);
            Ret::default()
        });
        let source_tbl = alloc_sentinel(e, 0xa00);
        e.mem.set_u8(source_tbl + 0x1a0 + (2 << 5) + 3, 1);
        e.mem.set_u32(
            source_tbl + 0x9a8 + 0x14,
            if s == 7 { 0 } else { dispatch_fn },
        );

        let model_first = alloc_sentinel(e, 0x20);
        let model_second_holder = alloc_sentinel(e, 0x30);
        let inner_first = alloc_sentinel(e, 0x10);
        let inner_second = alloc_sentinel(e, 0x10);
        e.mem.set_u32(model_first, inner_first);
        e.mem.set_u32(model_second_holder + 0x10, inner_second);
        e.mem.set_u32(inner_first, 2);
        e.mem.set_u32(inner_second, 3);

        // HAVOK doubles (non-target functions in HAVOK)
        e.register_double(0x0062_1240, move |_, _| {
            u32::from(matches!(s, 0..=2 | 8 | 9)).into_ret()
        });
        e.register_double(0x0062_1a40, move |_, _| (position + 4).into_ret());
        e.register_double(0x0062_0ff0, move |e, a| {
            push_log(e, log, 0x0ff0, a[0], 0);
            a[0].into_ret()
        });
        e.register_double(0x0062_1210, move |e, a| {
            e.mem.set_u8(a[1], u8::from(s == 3));
            a[1].into_ret()
        });
        e.register_double(0x0062_11b0, move |e, a| {
            push_log(e, log, 0x11b0, a[0], 0);
            Ret::default()
        });
        e.register_double(0x00c9_e990, move |e, a| {
            push_log(e, log, 0xe990, a[0], a[2]);
            Ret::default()
        });

        // External / unconverted callees
        e.register_double(0x0045_bb80, move |_, _| position.into_ret());
        e.register(0x0043_9ef0, |e, a| {
            e.mem.set_f32(a[1], 1.5);
            a[1].into_ret()
        });
        e.register_double(0x0045_7990, move |_, _| Ret {
            st0: if s == 1 { 7.625 } else { 19.125 },
            ..Ret::default()
        });
        e.register(0x0040_3e20, |_, a| (a[0] + 4).into_ret());
        e.register(0x004a_3e00, |e, a| {
            e.mem.set_f32(a[0] + 8, 5.1875);
            a[0].into_ret()
        });
        e.register_double(SET_FROM_HK, move |e, a| {
            e.mem.set_f32(a[0] + 8, if s == 4 { 8.25 } else { 2.125 });
            Ret::default()
        });
        e.register_double(0x0093_06d0, move |_, _| {
            if matches!(s, 3 | 4) {
                subject.into_ret()
            } else {
                0x9999u32.into_ret()
            }
        });
        e.register(0x0045_8700, |e, a| {
            let v = e.mem.u32(a[0] + a[2] * 4);
            e.mem.set_u32(a[1], v);
            a[1].into_ret()
        });
        e.register(0x0045_86d0, |e, a| Ret {
            st0: f64::from(e.mem.f32(a[0])),
            ..Ret::default()
        });
        e.register(0x0056_0d30, |_, a| (a[0] + a[1] * 4).into_ret());
        e.register(0x004a_3e90, |_, a| {
            let v = f32::from_bits(a[0]);
            Ret {
                st0: x87_load32(x87_mul_store32(v.to_bits(), 0.142875f32.to_bits())),
                ..Ret::default()
            }
        });
        e.register_double(0x0052_ce20, move |e, a| {
            push_log(e, log, 0xce20, a[0], a[1]);
            e.mem.set_u32(a[0], a[1]);
            Ret::default()
        });
        e.register_double(0x0043_b560, move |_, _| model_first.into_ret());
        e.register_double(PROXY_HOLDER, move |_, _| model_second_holder.into_ret());
        e.register(0x0046_0140, |_, a| (a[0] + 0x10).into_ret());
        e.register_double(PROXY_CELL_HANDLE, move |_, _| {
            if s == 5 { 0 } else { proxy_obj }.into_ret()
        });
        e.register(0x0054_1c80, |_, a| a[0].into_ret());
        e.register_double(0x004f_b070, move |_, _| {
            if s == 6 { 0 } else { source_tbl }.into_ret()
        });
        e.register_double(0x0053_7e90, move |e, a| {
            push_log(e, log, 0x7e90, a[0], a[1]);
            Ret::default()
        });
        e.register(0x0040_7840, |_, _| 0x7777u32.into_ret());
        e.register(0x004a_e6c0, |_, _| 0x8888u32.into_ret());
        e.register(0x0043_b230, |e, a| e.mem.u32(a[0]).into_ret());
        e.register(0x0056_09f0, |e, a| u32::from(e.mem.u8(a[0])).into_ret());
        e.register_double(0x0048_3710, move |e, a| {
            push_log(e, log, 0x3710, a[0], 0);
            Ret::default()
        });
        e.register(0x004a_e750, |_, _| 0x6666u32.into_ret());
        e.register_double(0x00a2_9680, move |e, a| {
            push_log(e, log, 0x9680, a[0], 0);
            Ret::default()
        });
        e.register(CONTROLLER_READ_FLOAT, |_, _| Ret {
            st0: f64::from(1.625f32),
            ..Ret::default()
        });
        e.register_double(CONTROLLER_WRITE_FLOAT, move |e, a| {
            push_log(e, log, 0x1b20, a[0], a[1]);
            Ret::default()
        });

        vec![this, subject, position, f_arg, 0x4015_5555] // 2.3333333f32
    })
    .run()
    .assert_same();
}

#[test]
fn proxy_query_block_set_float_quiets_snan_and_forwards() {
    Diff::new(entry!(
        0x0062_18d0,
        unplaced_a_006::proxy_query_block_set_float(u32, u32)
    ))
    .family_with_doubles(&HAVOK)
    .control_words(ROUNDING_BY_THREAD)
    .family_with_doubles(&FORMS)
    .inputs(&[Input::Of(FLOAT_BITS)])
    .setup(|e, case| {
        let this = alloc_sentinel(e, 0x20);
        e.register(0x0052_ce20, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            Ret::default()
        });
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn collision_dispatch_table_lookup_indexes_table() {
    Diff::new(entry!(
        0x0062_18f0,
        unplaced_a_006::collision_dispatch_table_lookup(u32, u32, u32) -> u32
    ))
    .family_with_doubles(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 3]), Input::Of(&[0, 5, 19])])
    .setup(|e, case| {
        let tbl = alloc_sentinel(e, 0xb00);
        let row = case.word(0);
        let col = case.word(1);
        let idx = ((row * 3 + col) % 7) as u8;
        e.mem.set_u8(tbl + 0x1a0 + (row << 5) + col, idx);
        for i in 0..7u32 {
            e.mem
                .set_u32(tbl + 0x9a8 + i * 0x14, 0x0050_0000 + i * 0x100);
        }
        vec![tbl, row, col]
    })
    .run()
    .assert_same();
}

#[test]
fn proxy_query_block_construct_calls_subconstructors() {
    Diff::new(entry!(
        0x0062_1930,
        unplaced_a_006::proxy_query_block_construct(u32) -> u32
    ))
    .family_with_doubles(&HAVOK)
    .family(&leaf::LEAVES)
    .setup(|e, _| vec![alloc_sentinel(e, 0x50)])
    .run()
    .assert_same();
}

#[test]
fn vector_triple_construct_returns_this() {
    Diff::new(entry!(
        0x0062_1990,
        unplaced_a_006::vector_triple_construct(u32) -> u32
    ))
    .family_with_doubles(&HAVOK)
    .family(&leaf::LEAVES)
    .setup(|e, _| vec![alloc_sentinel(e, 0x30)])
    .run()
    .assert_same();
}

#[test]
fn proxy_touch_world_slot_handles_null_and_nonnull_slot_result() {
    Diff::new(entry!(
        0x0062_19c0,
        unplaced_a_006::proxy_touch_world_slot(u32)
    ))
    .family_with_doubles(&HAVOK)
    .family_with_doubles(&DISPATCH)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let log = make_log(e);
        let vt = alloc_sentinel(e, 0xa0);
        let f94 = VT_BASE + 0x20;
        e.mem.set_u32(vt + 0x94, f94);
        let answer = if case.word(0) == 0 { 0 } else { 0x3344_5566 };
        e.register_double(f94, move |_, _| answer.into_ret());
        e.register_double(0x0048_3710, move |e, a| {
            push_log(e, log, 0x3710, a[0], 0);
            Ret::default()
        });
        let this = alloc_sentinel(e, 0x10);
        e.mem.set_u32(this, vt);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn proxy_move_phantom_handles_null_and_moves_phantom() {
    Diff::new(entry!(
        0x0062_19f0,
        unplaced_a_006::proxy_move_phantom(u32, u32)
    ))
    .family_with_doubles(&HAVOK)
    .control_words(ROUNDING_BY_THREAD)
    .family_with_doubles(&CRT)
    .family_with_doubles(&DISPATCH)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let log = make_log(e);
        let this = alloc_sentinel(e, 0x10);
        let pos = alloc_sentinel(e, 0x10);
        e.mem.set_f32(pos, 1.375);
        e.mem.set_f32(pos + 4, -2.625);
        e.mem.set_f32(pos + 8, 0.3125);
        let phantom = if case.word(0) == 0 { 0 } else { 0x7777_0001 };
        e.register_double(0x004a_e750, move |_, _| phantom.into_ret());
        e.register_double(0x00a2_9680, move |e, a| {
            push_log(e, log, 0x9680, a[0], 0);
            Ret::default()
        });
        e.register_double(0x00c9_e990, move |e, a| {
            push_log(e, log, 0xe990, a[0], a[2]);
            Ret::default()
        });
        vec![this, pos]
    })
    .run()
    .assert_same();
}

#[test]
fn island_activation_listener_destruct_restores_vtable() {
    Diff::new(entry!(
        0x0062_4210,
        unplaced_a_006::island_activation_listener_destruct(Ptr)
    ))
    .family_with_doubles(&HAVOK)
    .setup(|e, _| vec![alloc_sentinel(e, 0x10)])
    .run()
    .assert_same();
}

#[test]
fn fo_island_listener_destruct_restores_both_bases() {
    Diff::new(entry!(
        0x0062_4230,
        unplaced_a_006::fo_island_listener_destruct(Ptr)
    ))
    .family_with_doubles(&HAVOK)
    .family_with_doubles(&CELL_REFS)
    .setup(|e, _| {
        let log = make_log(e);
        let this = alloc_sentinel(e, 0x10);
        e.register_double(0x0055_4650, move |e, a| {
            push_log(e, log, 0x4650, a[0], 0);
            e.mem.set_u32(a[0], 0x0102_f13c);
            Ret::default()
        });
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn fo_island_listener_attach_handles_null_world_and_null_this() {
    Diff::new(entry!(
        0x0062_42a0,
        unplaced_a_006::fo_island_listener_attach(Ptr, Ptr)
    ))
    .family_with_doubles(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let log = make_log(e);
        let this = alloc_sentinel(e, 0x10);
        let world = alloc_sentinel(e, 0x10);
        e.register_double(0x00c9_38a0, move |e, a| {
            push_log(e, log, 0x38a0, a[0], a[1]);
            Ret::default()
        });
        e.register_double(0x00c9_3820, move |e, a| {
            push_log(e, log, 0x3820, a[0], a[1]);
            Ret::default()
        });
        match case.word(0) {
            0 => vec![this, 0],
            1 => vec![0, world],
            _ => vec![this, world],
        }
    })
    .run()
    .assert_same();
}

#[test]
fn fo_island_listener_detach_handles_null_world_and_null_this() {
    Diff::new(entry!(
        0x0062_42f0,
        unplaced_a_006::fo_island_listener_detach(Ptr, Ptr)
    ))
    .family_with_doubles(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let log = make_log(e);
        let this = alloc_sentinel(e, 0x10);
        let world = alloc_sentinel(e, 0x10);
        e.register_double(0x00c9_1840, move |e, a| {
            push_log(e, log, 0x1840, a[0], a[1]);
            Ret::default()
        });
        e.register_double(0x00c9_17a0, move |e, a| {
            push_log(e, log, 0x17a0, a[0], a[1]);
            Ret::default()
        });
        match case.word(0) {
            0 => vec![this, 0],
            1 => vec![0, world],
            _ => vec![this, world],
        }
    })
    .run()
    .assert_same();
}

#[test]
fn fo_island_listener_on_entity_covers_active_inactive_and_layer_paths() {
    Diff::new(entry!(
        0x0062_4340,
        unplaced_a_006::fo_island_listener_on_entity(Ptr, Ptr)
    ))
    .family_with_doubles(&HAVOK)
    .family(&leaf::LEAVES)
    .family_with_doubles(&AI)
    .family_with_doubles(&AI_QUERIES)
    .family_with_doubles(&CELL_REFS)
    .family_with_doubles(&DISPATCH)
    .family_with_doubles(&DRAW_F)
    .family_with_doubles(&FORMS)
    .family_with_doubles(&SCENE)
    .inputs(&[Input::Of(&[
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16,
    ])])
    .setup(|e, case| {
        let s = case.word(0);
        let log = make_log(e);
        e.map(ACTIVE_ISLAND_COUNTER, 4);
        e.set_global(ACTIVE_ISLAND_COUNTER, 7u32);

        let ref_vt = alloc_sentinel(e, 0x200);
        let f100 = VT_BASE + 0x30;
        let f150 = VT_BASE + 0x34;
        let f1d0 = VT_BASE + 0x38;
        e.mem.set_u32(ref_vt + 0x100, f100);
        e.mem.set_u32(ref_vt + 0x150, f150);
        e.mem.set_u32(ref_vt + 0x1d0, f1d0);

        let obj_vt = alloc_sentinel(e, 0x100);
        let fdc = VT_BASE + 0x3c;
        let fe4 = VT_BASE + 0x40;
        e.mem.set_u32(obj_vt + 0xdc, fdc);
        e.mem.set_u32(obj_vt + 0xe4, fe4);

        let this = alloc_sentinel(e, 0x10);
        let entity = alloc_sentinel(e, 0x20);
        let owner = alloc_sentinel(e, 0x20);
        let node3d = alloc_sentinel(e, 0x20);
        let refr = alloc_sentinel(e, 0x20);
        let cell_obj = alloc_sentinel(e, 0x20);
        let body = alloc_sentinel(e, 0x20);
        e.mem
            .set_u32(owner + 8, if matches!(s, 14 | 16) { 0 } else { node3d });
        e.mem.set_u32(refr, ref_vt);
        e.mem.set_u32(cell_obj, obj_vt);
        e.mem.set_u32(body, obj_vt);

        e.register_double(f100, move |_, _| u32::from(matches!(s, 3 | 13)).into_ret());
        e.register_double(f150, move |_, _| u32::from(s == 1).into_ret());
        e.register_double(f1d0, move |_, _| node3d.into_ret());
        e.register_double(fdc, move |e, a| {
            push_log(e, log, 0xdc, a[0], a[1]);
            Ret::default()
        });
        e.register_double(fe4, move |e, a| {
            push_log(e, log, 0xe4, a[0], a[1]);
            Ret::default()
        });

        e.register_double(0x00c9_bff0, move |e, a| {
            e.mem
                .set_u8(a[1], u8::from(matches!(s, 1..=3 | 7..=10 | 16)));
            a[1].into_ret()
        });
        e.register_double(0x0043_b4d0, move |_, _| {
            if matches!(s, 5 | 6 | 11..=15) {
                0x14u32
            } else {
                0x05
            }
            .into_ret()
        });
        e.register(0x0056_09f0, |e, a| u32::from(e.mem.u8(a[0])).into_ret());
        e.register_double(0x004b_5a50, move |_, _| {
            if matches!(s, 7 | 15) { 0 } else { owner }.into_ret()
        });
        e.register_double(0x0056_f930, move |_, _| {
            if s == 8 || s == 11 { 0 } else { refr }.into_ret()
        });
        e.register_double(0x008d_6f30, move |_, _| {
            if s == 9 { 0u32 } else { 0x4444 }.into_ret()
        });
        e.register_double(0x0054_97a0, move |_, _| {
            if s == 10 { 0 } else { cell_obj }.into_ret()
        });
        e.register_double(0x008c_7aa0, move |_, _| u32::from(s == 1).into_ret());
        e.register_double(0x0054_abd0, move |e, a| {
            push_log(e, log, 0xabd0, a[0], a[1]);
            Ret::default()
        });
        e.register(0x0046_0140, |_, a| (a[0] + 0x10).into_ret());
        e.register(0x0043_b540, |_, _| 0x14u32.into_ret());
        e.register(0x008c_71b0, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            a[0].into_ret()
        });
        e.register_double(0x004b_5a80, move |_, _| {
            if s == 12 { 0 } else { body }.into_ret()
        });
        e.register_double(0x0043_b300, move |_, _| u32::from(s == 5).into_ret());

        vec![this, if s == 0 { 0 } else { entity }]
    })
    .run()
    .assert_same();
}

#[test]
fn increment_active_island_counter_wraps_and_stores() {
    Diff::new(entry!(
        0x0062_4560,
        unplaced_a_006::increment_active_island_counter() -> u32
    ))
    .family_with_doubles(&HAVOK)
    .inputs(&[Input::Of(&[0, 41, u32::MAX])])
    .setup(|e, case| {
        e.map(ACTIVE_ISLAND_COUNTER, 4);
        e.set_global(ACTIVE_ISLAND_COUNTER, case.word(0));
        vec![]
    })
    .run()
    .assert_same();
}

#[test]
fn fo_island_listener_on_activate_marks_and_wakes_entities() {
    Diff::new(entry!(
        0x0062_4580,
        unplaced_a_006::fo_island_listener_on_activate(Ptr, Ptr)
    ))
    .family_with_doubles(&HAVOK)
    .family(&leaf::LEAVES)
    .family_with_doubles(&AI)
    .family_with_doubles(&AI_QUERIES)
    .family_with_doubles(&CELL_REFS)
    .family_with_doubles(&ENV)
    .family_with_doubles(&FORMS)
    .family_with_doubles(&SCENE)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .setup(|e, case| {
        let s = case.word(0);
        let log = make_log(e);
        e.map(ACTIVE_ISLAND_COUNTER, 4);
        e.set_global(ACTIVE_ISLAND_COUNTER, 3u32);

        let ref_vt = alloc_sentinel(e, 0x200);
        let f48 = VT_BASE + 0x44;
        let f100 = VT_BASE + 0x48;
        let f150 = VT_BASE + 0x4c;
        let f1d0 = VT_BASE + 0x50;
        e.mem.set_u32(ref_vt + 0x48, f48);
        e.mem.set_u32(ref_vt + 0x100, f100);
        e.mem.set_u32(ref_vt + 0x150, f150);
        e.mem.set_u32(ref_vt + 0x1d0, f1d0);

        let obj_vt = alloc_sentinel(e, 0x100);
        let fdc = VT_BASE + 0x54;
        e.mem.set_u32(obj_vt + 0xdc, fdc);

        let this = alloc_sentinel(e, 0x10);
        let island = alloc_sentinel(e, 0x60);
        let arr_buf = alloc_sentinel(e, 0x10);
        let e0 = alloc_sentinel(e, 0x10);
        let e1 = alloc_sentinel(e, 0x10);
        let e2 = alloc_sentinel(e, 0x10);
        let r1 = alloc_sentinel(e, 0x20);
        let r2 = alloc_sentinel(e, 0x20);
        let cell_obj = alloc_sentinel(e, 0x20);
        e.mem.set_u32(r1, ref_vt);
        e.mem.set_u32(r2, ref_vt);
        e.mem.set_u32(r1 + 4, 1); // slot 100 true -> skip
        e.mem.set_u32(r2 + 4, 0); // slot 100 false -> wake
        e.mem.set_u32(cell_obj, obj_vt);

        let o1 = alloc_sentinel(e, 0x10);
        let o2 = alloc_sentinel(e, 0x10);
        e.mem.set_u32(o1 + 8, r1);
        e.mem.set_u32(o2 + 8, if s == 7 { 0 } else { r2 });
        e.mem.set_u32(e0, 0);
        e.mem.set_u32(e1, o1);
        e.mem.set_u32(e2, o2);

        e.mem.set_u32(arr_buf, e0);
        e.mem.set_u32(arr_buf + 4, e1);
        e.mem.set_u32(arr_buf + 8, e2);
        e.mem.set_u32(island + 0x48, arr_buf);
        e.mem.set_u32(
            island + 0x4c,
            match s {
                1 => 0,
                6 => u32::MAX,
                _ => 3,
            },
        );

        e.register_double(f48, move |e, a| {
            push_log(e, log, 0x48, a[0], a[1]);
            Ret::default()
        });
        e.register(f100, |e, a| e.mem.u32(a[0] + 4).into_ret());
        e.register_double(f150, move |_, _| u32::from(s != 4).into_ret());
        e.register(f1d0, |_, _| 0x5555u32.into_ret());
        e.register_double(fdc, move |e, a| {
            push_log(e, log, 0xdc, a[0], a[1]);
            Ret::default()
        });
        e.register(0x0062_9ab0, |e, a| (e.mem.u32(a[0]) + a[1] * 4).into_ret());
        e.register(0x004b_5a50, |e, a| e.mem.u32(a[0]).into_ret());
        e.register(0x0056_f930, |_, a| a[0].into_ret());
        e.register_double(0x008d_6f30, move |_, _| {
            if s == 4 { 0u32 } else { 0x4444 }.into_ret()
        });
        e.register_double(0x0054_97a0, move |_, _| {
            if s == 5 { 0 } else { cell_obj }.into_ret()
        });
        e.register_double(0x008c_7aa0, move |_, _| u32::from(s == 3).into_ret());
        e.register_double(0x0054_abd0, move |e, a| {
            push_log(e, log, 0xabd0, a[0], a[1]);
            Ret::default()
        });

        vec![this, if s == 0 { 0 } else { island }]
    })
    .run()
    .assert_same();
}

#[test]
fn island_entities_array_adds_0x48() {
    Diff::new(entry!(
        0x0062_4700,
        unplaced_a_006::island_entities_array(Ptr) -> u32
    ))
    .family_with_doubles(&HAVOK)
    .inputs(&[Input::Of(&[0x1000, 0x1234_5600, 0xffff_ffd0])])
    .run()
    .assert_same();
}

fn register_rotation_copy(e: &mut Engine) {
    e.register(0x004b_4cf0, |_, a| (a[0] + a[1] * 0x10).into_ret());
    e.register(0x004a_3970, |e, a| {
        for i in 0..3u32 {
            let w = e.mem.u32(a[1] + i * 4);
            e.mem.set_u32(a[0] + i * 4, w);
        }
        a[0].into_ret()
    });
    e.register(0x0047_69c0, |e, a| {
        for i in 0..3u32 {
            let w = e.mem.u32(a[2] + i * 4);
            e.mem.set_u32(a[0] + (i * 3 + a[1]) * 4, w);
        }
        Ret::default()
    });
}

fn register_transform_copy(e: &mut Engine) {
    register_rotation_copy(e);
    e.register(0x0043_6aa0, |_, a| (a[0] + 0x30).into_ret());
    e.register(0x0045_8620, |e, a| {
        for i in 0..3u32 {
            let w = e.mem.u32(a[1] + i * 4);
            e.mem.set_u32(a[0] + i * 4, w);
        }
        a[0].into_ret()
    });
}

#[test]
fn fo_island_listener_on_deactivate_covers_lighting_jip_seam_and_transform_sync() {
    Diff::new(entry!(
        0x0062_4720,
        unplaced_a_006::fo_island_listener_on_deactivate(Ptr, Ptr)
    ))
    .family_with_doubles(&HAVOK)
    .family(&leaf::LEAVES)
    .family_with_doubles(&AI_QUERIES)
    .family_with_doubles(&CELL_REFS)
    .family_with_doubles(&DISPATCH)
    .family_with_doubles(&DRAW_F)
    .family_with_doubles(&ENV)
    .family_with_doubles(&EXTRA_DATA)
    .family_with_doubles(&FORMS)
    .family_with_doubles(&MULTIBOUND)
    .family_with_doubles(&NIMAIN)
    .family_with_doubles(&SCENE)
    .family_with_doubles(&SCRIPTS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
    ])])
    .setup(|e, case| {
        let s = case.word(0);
        let log = make_log(e);
        e.map(ACTIVE_ISLAND_COUNTER, 4);
        e.set_global(ACTIVE_ISLAND_COUNTER, 9u32);
        e.map(ASH_PILE_FORM_A, 4);
        e.map(ASH_PILE_FORM_B, 4);
        e.set_global(ASH_PILE_FORM_A, 0xaaaa_1111u32);
        e.set_global(ASH_PILE_FORM_B, 0xbbbb_2222u32);

        let ref_vt = alloc_sentinel(e, 0x340);
        let f100 = VT_BASE + 0x60;
        let f150 = VT_BASE + 0x64;
        let f1d0 = VT_BASE + 0x68;
        let f224 = VT_BASE + 0x6c;
        let f31c = VT_BASE + 0x70;
        e.mem.set_u32(ref_vt + 0x100, f100);
        e.mem.set_u32(ref_vt + 0x150, f150);
        e.mem.set_u32(ref_vt + 0x1d0, f1d0);
        e.mem.set_u32(ref_vt + 0x224, f224);
        e.mem.set_u32(ref_vt + 0x31c, f31c);

        let body_vt = alloc_sentinel(e, 0x120);
        let fb8 = VT_BASE + 0x74;
        let fe4 = VT_BASE + 0x78;
        let ff4 = VT_BASE + 0x7c;
        e.mem.set_u32(body_vt + 0xb8, fb8);
        e.mem.set_u32(body_vt + 0xe4, fe4);
        e.mem.set_u32(body_vt + 0xf4, ff4);

        let this = alloc_sentinel(e, 0x10);
        let island = alloc_sentinel(e, 0x60);
        let entity = alloc_sentinel(e, 0x20);
        let owner = alloc_sentinel(e, 0x20);
        let node3d = alloc_sentinel(e, 0x20);
        let refr = alloc_sentinel(e, 0x30);
        let body = alloc_sentinel(e, 0x20);
        e.mem.set_u32(owner, body_vt);
        e.mem.set_u32(owner + 8, if s == 19 { 0 } else { node3d });
        e.mem.set_u32(refr, ref_vt);
        e.mem.set_u32(
            refr + 0x20,
            match s {
                1 => 0xaaaa_1111,
                2 => 0xbbbb_2222,
                _ => 0xcccc_3333,
            },
        );
        e.mem.set_u32(body, body_vt);

        let arr_buf = alloc_sentinel(e, 8);
        e.mem.set_u32(arr_buf, entity);
        e.mem.set_u32(arr_buf + 4, entity);
        e.mem.set_u32(entity, if s == 20 { 0 } else { owner });
        e.mem.set_u32(island + 0x48, arr_buf);
        e.mem.set_u32(
            island + 0x4c,
            match s {
                7 => 0,
                15 => 2,
                _ => 1,
            },
        );

        e.register_double(f100, move |_, _| u32::from(matches!(s, 8 | 18)).into_ret());
        e.register_double(f150, move |_, _| u32::from(s != 9).into_ret());
        e.register_double(f1d0, move |_, _| node3d.into_ret());
        e.register_double(f224, move |_, _| u32::from(s == 1).into_ret());
        e.register_double(f31c, move |e, a| {
            push_log(e, log, 0x31c, a[0], 0);
            Ret::default()
        });
        e.register_double(fb8, move |e, a| {
            push_log(e, log, 0xb8, a[0], e.mem.u32(a[1]));
            Ret::default()
        });
        e.register_double(fe4, move |e, a| {
            push_log(e, log, 0xe4, a[0], a[1]);
            if s == 15 {
                // Invalidate the owner before the listener fetches it again.
                e.mem.set_u32(entity, 0);
            }
            Ret::default()
        });
        e.register_double(ff4, move |e, a| {
            e.mem.set_f32(a[1], -1.375);
            e.mem.set_f32(a[1] + 0x34, 3.625);
            push_log(e, log, 0xf4, a[0], a[1]);
            Ret::default()
        });

        e.register_double(0x00c6_a350, move |e, a| {
            push_log(e, log, 0xa350, a[0], a[1]);
            Ret::default()
        });
        e.register_double(0x0043_b4d0, move |_, _| {
            if matches!(s, 1 | 13..=20) {
                0x14u32
            } else {
                0x05
            }
            .into_ret()
        });

        e.register(0x0062_9ab0, |e, a| (e.mem.u32(a[0]) + a[1] * 4).into_ret());
        e.register_double(0x004b_5a50, |e, a| e.mem.u32(a[0]).into_ret());
        e.register_double(0x0056_f930, move |_, _| {
            if s == 13 { 0 } else { refr }.into_ret()
        });
        e.register(0x005d_43c0, |_, a| (a[0] + 0x44).into_ret());
        e.register_double(0x0042_e250, move |_, _| u32::from(s == 10).into_ret());
        e.register_double(0x0062_4b70, move |_, a| {
            // Scenario 2: flag 8 set, flag 0x80 clear -> takes lighting branch!
            u32::from((s == 2 && a[1] == 8) || s == 11).into_ret()
        });
        e.register_double(0x008d_6f30, move |_, _| {
            if s == 12 { 0u32 } else { 0x4444 }.into_ret()
        });
        e.register_double(0x0054_8880, move |e, a| {
            push_log(e, log, 0x8880, a[0], a[1]);
            Ret::default()
        });
        e.register(0x0045_0b80, |_, _| 0x7777u32.into_ret());
        e.register_double(0x00b5_d9f0, move |e, a| {
            push_log(e, log, 0xd9f0, a[0], a[1]);
            Ret::default()
        });
        e.register(0x0046_0140, |_, a| (a[0] + 0x10).into_ret());
        e.register(0x0043_b540, |_, _| 0x14u32.into_ret());
        e.register(0x008c_71b0, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            a[0].into_ret()
        });
        e.register_double(0x004b_5a80, move |_, _| {
            if s == 16 { 0 } else { body }.into_ret()
        });
        e.register_double(0x0043_b300, move |_, _| u32::from(s != 17).into_ret());
        e.register_double(0x0047_b4d0, move |_, _| u32::from(s == 14).into_ret());
        e.register_double(0x0057_3f00, move |e, a| {
            push_log(e, log, 0x3f00, a[0], a[1]);
            Ret::default()
        });
        e.register(STACK_TRANSFORM_CONSTRUCT, |e, a| {
            for i in 0..16u32 {
                e.mem.set_u32(a[0] + i * 4, 0x3000 + i);
            }
            a[0].into_ret()
        });
        e.register(0x0047_6a80, |e, a| {
            e.mem.set_u32(a[0], 0);
            a[0].into_ret()
        });
        register_transform_copy(e);

        // JIP seam 00624958 coverage: scenarios 4 (Some(0)), 5 (Some(1)), 6 (None)
        if matches!(s, 4..=6) {
            e.set_jip_patches(jip_patches::INSTALLED);
            let answer: engine_core::extend::SiteFn = match s {
                4 => |_, _| Some(0),
                5 => |_, _| Some(1),
                _ => |_, _| None,
            };
            e.on_site(SiteSlot::new(Owner::Jip, 0x0062_4958), answer);
        }

        vec![this, if s == 0 { 0 } else { island }]
    })
    .run()
    .assert_same();
}

#[test]
fn hk_to_ni_transform_copy_copies_rotation_and_translation() {
    Diff::new(entry!(
        0x0062_4ad0,
        unplaced_a_006::hk_to_ni_transform_copy(Ptr, Ptr) -> Ptr
    ))
    .family_with_doubles(&HAVOK)
    .family(&leaf::LEAVES)
    .family_with_doubles(&CELL_REFS)
    .family_with_doubles(&DISPATCH)
    .control_words(ROUNDING_BY_THREAD)
    .setup(|e, _| {
        let src = alloc_sentinel(e, 0x40);
        let dst = alloc_sentinel(e, 0x34);
        for i in 0..16u32 {
            e.mem.set_u32(src + i * 4, 0x3fa0_0000 + i * 0x09_0000);
        }
        register_transform_copy(e);
        vec![dst, src]
    })
    .run()
    .assert_same();
}

#[test]
fn hk_to_ni_rotation_copy_copies_three_columns() {
    Diff::new(entry!(
        0x0062_4b10,
        unplaced_a_006::hk_to_ni_rotation_copy(Ptr, Ptr) -> Ptr
    ))
    .family_with_doubles(&HAVOK)
    .family(&leaf::LEAVES)
    .family_with_doubles(&CELL_REFS)
    .family_with_doubles(&DISPATCH)
    .control_words(ROUNDING_BY_THREAD)
    .setup(|e, _| {
        let src = alloc_sentinel(e, 0x30);
        let dst = alloc_sentinel(e, 0x24);
        for i in 0..12u32 {
            e.mem
                .set_u32(src + i * 4, (-1.375f32 + i as f32 * 0.1875).to_bits());
        }
        register_rotation_copy(e);
        vec![dst, src]
    })
    .run()
    .assert_same();
}

#[test]
fn collision_object_flag_8_forwards_get_step() {
    Diff::new(entry!(
        0x0062_4bb0,
        unplaced_a_006::collision_object_flag_8(Ptr) -> u32
    ))
    .family_with_doubles(&HAVOK)
    .family_with_doubles(&FORMS)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let this = alloc_sentinel(e, 0x10);
        let ans = case.word(0);
        e.register_double(0x0047_b4d0, move |_, a| {
            u32::from(a[1] == 8 && ans != 0).into_ret()
        });
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn clear_active_island_counter_zeroes_global() {
    Diff::new(entry!(
        0x0062_4bd0,
        unplaced_a_006::clear_active_island_counter()
    ))
    .family_with_doubles(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 0x1234_5678])])
    .setup(|e, case| {
        e.map(ACTIVE_ISLAND_COUNTER, 4);
        e.set_global(ACTIVE_ISLAND_COUNTER, case.word(0));
        vec![]
    })
    .run()
    .assert_same();
}

#[test]
fn fo_island_listener_entity_deleting_thunk_adjusts_this_by_minus_4() {
    Diff::new(entry!(
        0x0062_4be0,
        unplaced_a_006::fo_island_listener_entity_deleting_thunk(Ptr, u32) -> u32
    ))
    .family_with_doubles(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 3])])
    .setup(|e, case| {
        let log = make_log(e);
        let this = alloc_sentinel(e, 0x10) + 4;
        e.register_double(ISLAND_DELETING_DTOR, move |e, a| {
            push_log(e, log, 0x4190, a[0], a[1]);
            a[0].wrapping_add(a[1]).into_ret()
        });
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn loaded_area_bound_update_builds_six_wall_box_and_scans_lists() {
    Diff::new(entry!(
        0x0062_86f0,
        unplaced_a_006::loaded_area_bound_update(Ptr)
    ))
    .family_with_doubles(&HAVOK)
    .family(&leaf::LEAVES)
    .control_words(ROUNDING_BY_THREAD)
    .family_with_doubles(&AI)
    .family_with_doubles(&CELL_REFS)
    .family_with_doubles(&CRT)
    .family_with_doubles(&DISPATCH)
    .family_with_doubles(&ENV)
    .family(&FORMS)
    .family_with_doubles(&GAME_UPDATE)
    .family(&PATHING)
    .family_with_doubles(&SCENE)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let s = case.word(0);
        let log = make_log(e);
        map_bound_constants(e, 0xff7f_ffee, 0x7f7f_ffee, 0x3c23_d70a);

        let this = alloc_sentinel(e, 0x30);
        for i in 0..6u32 {
            let wall = alloc_sentinel(e, 0x10);
            let proxy = alloc_sentinel(e, 0xd0);
            let lo = -1.375f32 - (i as f32) * 0.625;
            let hi = 2.125f32 + (i as f32) * 0.375;
            for lane in 0..4u32 {
                e.mem
                    .set_f32(proxy + 0xb0 + lane * 4, lo - lane as f32 * 0.125);
                e.mem
                    .set_f32(proxy + 0xc0 + lane * 4, hi + lane as f32 * 0.25);
            }
            e.mem.set_u32(wall, proxy);
            e.mem.set_u32(this + 8 + i * 4, wall);
        }
        let cell = alloc_sentinel(e, 0x10);
        let data = alloc_sentinel(e, 0x120);
        // Empty phantom/island arrays so sub-walkers run cleanly without extra setup
        e.mem.set_u32(data + 0x2c, 0);
        e.mem.set_u32(data + 0x38, 0);
        e.mem.set_u32(data + 0x114, 0);
        e.mem.set_u32(this + 0x20, cell);

        e.register_double(0x0062_81a0, |e, a| {
            for i in 0..8u32 {
                let w = e.mem.u32(a[1] + i * 4);
                e.mem.set_u32(a[0] + i * 4, w);
            }
            a[0].into_ret()
        });
        e.register(0x0043_7c10, |e, a| {
            for i in 0..8u32 {
                e.mem.set_u32(a[0] + i * 4, 0);
            }
            a[0].into_ret()
        });
        e.register(0x0045_89c0, |e, a| {
            for i in 0..4u32 {
                e.mem.set_u32(a[0] + i * 4, a[1]);
            }
            Ret::default()
        });
        e.register(0x004a_e750, |e, a| e.mem.u32(a[0]).into_ret());
        e.register_double(0x00a2_9680, move |e, a| {
            push_log(e, log, 0x9680, a[0], 0);
            Ret::default()
        });
        e.register(0x0098_4230, |_, a| (a[0] + 0xb0).into_ret());
        e.register(0x0045_8b20, |e, _| alloc_sentinel(e, 0x10).into_ret());
        e.register(SET_FROM_HK, |e, a| {
            for i in 0..4u32 {
                let w = e.mem.u32(a[1] + i * 4);
                e.mem.set_u32(a[0] + i * 4, w);
            }
            Ret::default()
        });
        e.register_double(0x0045_43c0, move |_, _| {
            if s == 0 { 0 } else { cell }.into_ret()
        });
        e.register_double(0x0054_1c80, move |_, _| {
            if s == 1 { 0 } else { data }.into_ret()
        });
        e.register(0x0062_99a0, |e, a| {
            e.mem.set_u32(a[0], 0);
            e.mem.set_u32(a[0] + 4, 0);
            a[0].into_ret()
        });
        e.register_double(0x0062_9b40, move |e, a| {
            push_log(e, log, 0x9b40, a[0], 0);
            Ret::default()
        });
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn world_phantoms_array_adds_0x110() {
    Diff::new(entry!(
        0x0062_88a0,
        unplaced_a_006::world_phantoms_array(Ptr) -> Ptr
    ))
    .family_with_doubles(&HAVOK)
    .inputs(&[Input::Of(&[0x1000, 0x1234_5000, 0xffff_ff00])])
    .run()
    .assert_same();
}

#[test]
fn proxy_get_aabb_handles_present_and_null_proxy() {
    Diff::new(entry!(
        0x0062_88c0,
        unplaced_a_006::proxy_get_aabb(Ptr, Ptr)
    ))
    .family_with_doubles(&HAVOK)
    .family_with_doubles(&AI)
    .family_with_doubles(&CRT)
    .family_with_doubles(&DISPATCH)
    .family_with_doubles(&SCENE)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let log = make_log(e);
        let this = alloc_sentinel(e, 0x10);
        let out = alloc_sentinel(e, 0x20);
        let proxy = alloc_sentinel(e, 0xd0);
        for i in 0..8u32 {
            e.mem.set_u32(
                proxy + 0xb0 + i * 4,
                (2.375f32 + i as f32 * 0.3125).to_bits(),
            );
        }
        let zero = alloc_sentinel(e, 0x10);
        for i in 0..4u32 {
            e.mem.set_u32(zero + i * 4, 0);
        }
        let has_proxy = case.word(0) != 0;
        e.register_double(0x004a_e750, move |_, _| {
            if has_proxy { proxy } else { 0 }.into_ret()
        });
        e.register_double(0x00a2_9680, move |e, a| {
            push_log(e, log, 0x9680, a[0], 0);
            Ret::default()
        });
        e.register(0x0098_4230, |_, a| (a[0] + 0xb0).into_ret());
        e.register_double(0x0045_8b20, move |_, _| zero.into_ret());
        e.register_double(0x0062_81a0, |e, a| {
            for i in 0..8u32 {
                let w = e.mem.u32(a[1] + i * 4);
                e.mem.set_u32(a[0] + i * 4, w);
            }
            a[0].into_ret()
        });
        vec![this, out]
    })
    .run()
    .assert_same();
}

#[test]
fn aabb_from_min_max_copies_both_vectors() {
    Diff::new(entry!(
        0x0062_8950,
        unplaced_a_006::aabb_from_min_max(Ptr, Ptr, Ptr) -> Ptr
    ))
    .family_with_doubles(&HAVOK)
    .family(&DISPATCH)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let this = alloc_sentinel(e, 0x20);
        let min = if case.word(0) == 0 {
            alloc_sentinel(e, 0x10)
        } else {
            this + 0x10
        };
        let max = alloc_sentinel(e, 0x10);
        for i in 0..4u32 {
            e.mem.set_f32(min + i * 4, -3.125 - i as f32 * 0.25);
            e.mem.set_f32(max + i * 4, 5.625 + i as f32 * 0.375);
        }
        vec![this, min, max]
    })
    .run()
    .assert_same();
}

fn register_aabb_helpers(e: &mut Engine) {
    e.register(STORE_CONTAINMENT_FLAG, |e, a| {
        e.mem.set_u8(a[0], a[1] as u8);
        a[0].into_ret()
    });
}

fn setup_bound_queries(e: &mut Engine) -> u32 {
    let bounds = alloc_sentinel(e, 0x20);
    for i in 0..4u32 {
        e.mem.set_f32(bounds + i * 4, -5.375 - i as f32 * 0.25);
        e.mem
            .set_f32(bounds + 0x10 + i * 4, 4.875 + i as f32 * 0.125);
    }

    let filler_vt = alloc_sentinel(e, 0x50);
    let f3c = VT_BASE + 0x80;
    e.mem.set_u32(filler_vt + 0x3c, f3c);
    let filler = alloc_sentinel(e, 0x10);
    e.mem.set_u32(filler, filler_vt);
    e.register(f3c, |e, a| {
        let outside = e.mem.u32(a[1]) != 0;
        let (lo, hi) = if outside {
            (10.375f32, 12.125f32)
        } else {
            (-1.625, 1.875)
        };
        for i in 0..4u32 {
            e.mem.set_f32(a[2] + i * 4, lo - i as f32 * 0.125);
            e.mem.set_f32(a[2] + 0x10 + i * 4, hi + i as f32 * 0.25);
        }
        Ret::default()
    });

    e.register(0x0043_7c10, |e, a| {
        for i in 0..8u32 {
            e.mem.set_u32(a[0] + i * 4, 0);
        }
        a[0].into_ret()
    });
    e.register(0x0062_9ab0, |e, a| (e.mem.u32(a[0]) + a[1] * 4).into_ret());
    e.register(0x0046_0140, |_, a| (a[0] + 0x10).into_ret());
    e.register_double(0x0062_86d0, move |_, _| filler.into_ret());
    e.register(0x007d_6bb0, |_, a| (a[0] + 0x14).into_ret());
    e.register(0x0056_09f0, |e, a| u32::from(e.mem.u8(a[0])).into_ret());
    bounds
}

#[test]
fn loaded_area_bound_check_islands_filters_deduplicates_and_warps() {
    Diff::new(entry!(
        0x0062_8980,
        unplaced_a_006::loaded_area_bound_check_islands(Ptr, Ptr, Ptr)
    ))
    .family_with_doubles(&HAVOK)
    .family(&leaf::LEAVES)
    .family_with_doubles(&AI)
    .family_with_doubles(&CELL_REFS)
    .family_with_doubles(&DISPATCH)
    .family_with_doubles(&ENV)
    .family_with_doubles(&FORMS)
    .family_with_doubles(&PATHING)
    .family_with_doubles(&SCENE)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let log = make_log(e);
        register_aabb_helpers(e);
        // The first body collects its peer. Encountering the peer again
        // must skip a second warp, even though both are eligible.
        let WarpBody {
            this,
            reference,
            peer,
            ..
        } = setup_warp_body(e, 7);
        let bounds = setup_bound_queries(e);

        let groups = alloc_sentinel(e, 0x10);
        if case.word(0) == 0 {
            e.mem.set_u32(groups, 0);
            e.mem.set_u32(groups + 4, 0);
        } else {
            let island = alloc_sentinel(e, 0x60);
            let group_buf = alloc_sentinel(e, 4);
            e.mem.set_u32(group_buf, island);
            e.mem.set_u32(groups, group_buf);
            e.mem.set_u32(groups + 4, 1);

            let configs = [
                (2, 1), // no shape
                (1, 0), // no reference
                (0, 1), // inside -> skipped
                (1, 4), // kind 4 -> excluded
                (1, 5), // kind 5 -> excluded
                (1, 7), // kind 7 -> excluded
                (1, 2), // qualifying ref A
                (1, 3), // peer of A (deduplicated)
            ];
            let count = configs.len() as u32;
            let ent_buf = alloc_sentinel(e, count * 4);
            for (i, &(outside, kind)) in configs.iter().enumerate() {
                let ent = alloc_sentinel(e, 0x40);
                e.mem.set_u32(ent + 0x10, u32::from(outside != 2));
                e.mem.set_u32(ent + 0x24, outside);
                let rf = if kind == 0 {
                    0
                } else if kind == 2 {
                    reference
                } else if kind == 3 {
                    peer
                } else {
                    let r = alloc_sentinel(e, 0x10);
                    e.mem.set_u32(r, kind);
                    r
                };
                e.mem.set_u32(ent + 0x18, rf);
                e.mem.set_u32(ent_buf + (i as u32) * 4, ent);
            }
            e.mem.set_u32(island + 0x48, ent_buf);
            e.mem.set_u32(island + 0x4c, count);
        }

        e.register(0x0062_99a0, |e, a| {
            let buf = alloc_sentinel(e, 0x40);
            e.mem.set_u32(a[0], buf);
            e.mem.set_u32(a[0] + 4, 0);
            a[0].into_ret()
        });
        e.register(0x0096_11e0, |_, a| a[0].into_ret());
        e.register(0x004b_59f0, |e, a| e.mem.u32(a[0] + 8).into_ret());
        e.register_double(0x0051_7670, move |e, a| {
            if a[0] == reference || a[0] == peer {
                2u32
            } else {
                e.mem.u32(a[0])
            }
            .into_ret()
        });
        e.register(0x0062_99c0, |e, a| {
            let buf = e.mem.u32(a[0]);
            let n = e.mem.u32(a[0] + 4);
            let v = e.mem.u32(a[1]);
            e.mem.set_u32(buf + n * 4, v);
            e.mem.set_u32(a[0] + 4, n + 1);
            Ret::default()
        });
        e.register(0x0062_9f10, |e, a| {
            let buf = e.mem.u32(a[0]);
            let n = e.mem.u32(a[0] + 4);
            let target = e.mem.u32(a[1]);
            for i in 0..n {
                if e.mem.u32(buf + i * 4) == target {
                    return i.into_ret();
                }
            }
            u32::MAX.into_ret()
        });
        e.register(0x004b_5a80, |_, a| a[0].into_ret());
        e.register_double(0x0062_9b40, move |e, a| {
            push_log(e, log, 0x9b40, a[0], 0);
            Ret::default()
        });
        vec![this, bounds, groups]
    })
    .run()
    .assert_same();
}

#[test]
fn aabb_overlaps_box_tests_intersecting_and_disjoint_boxes() {
    Diff::new(entry!(
        0x0062_8c50,
        unplaced_a_006::aabb_overlaps_box(Ptr, Ptr) -> u32
    ))
    .family_with_doubles(&HAVOK)
    .family_with_doubles(&CELL_REFS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        register_aabb_helpers(e);
        let a = alloc_sentinel(e, 0x20);
        let b = alloc_sentinel(e, 0x20);
        let (amin, amax) = ([-2.5f32, -1.25, -0.5, 0.0], [2.5f32, 1.25, 0.5, 0.0]);
        let (bmin, bmax) = match case.word(0) {
            0 => ([-1.0f32, -0.5, 0.0, 0.0], [3.0, 2.0, 1.0, 0.0]), // overlaps
            1 => ([3.0f32, -0.5, 0.0, 0.0], [4.0, 2.0, 1.0, 0.0]),  // disjoint on x
            _ => ([-1.0f32, -0.5, -2.0, 0.0], [1.0, 1.0, -0.75, 0.0]), // disjoint on z
        };
        for i in 0..4usize {
            e.mem.set_f32(a + (i as u32) * 4, amin[i]);
            e.mem.set_f32(a + 0x10 + (i as u32) * 4, amax[i]);
            e.mem.set_f32(b + (i as u32) * 4, bmin[i]);
            e.mem.set_f32(b + 0x10 + (i as u32) * 4, bmax[i]);
        }
        vec![a, b]
    })
    .run()
    .assert_same();
}

#[test]
fn vector_and_lanes_masks_four_lanes_with_aliasing() {
    Diff::new(entry!(
        0x0062_8cc0,
        unplaced_a_006::vector_and_lanes(Ptr, Ptr, Ptr)
    ))
    .family_with_doubles(&HAVOK)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let a = alloc_sentinel(e, 0x10);
        let b = alloc_sentinel(e, 0x10);
        let dst = if case.word(0) == 0 {
            alloc_sentinel(e, 0x10)
        } else if case.word(0) == 1 {
            a
        } else {
            b
        };
        let av = [
            0xffff_00ffu32,
            1.375f32.to_bits(),
            (-2.625f32).to_bits(),
            0x8000_0001,
        ];
        let bv = [0x0f0f_f0f0u32, 0xf0f0_0f0f, 0x5555_aaaa, 0xffff_ffff];
        for i in 0..4usize {
            e.mem.set_u32(a + (i as u32) * 4, av[i]);
            e.mem.set_u32(b + (i as u32) * 4, bv[i]);
        }
        vec![dst, a, b]
    })
    .run()
    .assert_same();
}

#[test]
fn aabb_contains_box_tests_contained_and_outside_boxes() {
    Diff::new(entry!(
        0x0062_8d10,
        unplaced_a_006::aabb_contains_box(Ptr, Ptr, Ptr) -> Ptr
    ))
    .family_with_doubles(&HAVOK)
    .family_with_doubles(&CELL_REFS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        register_aabb_helpers(e);
        let a = alloc_sentinel(e, 0x20);
        let b = alloc_sentinel(e, 0x20);
        let out = alloc_sentinel(e, 4);
        for i in 0..4u32 {
            e.mem.set_f32(a + i * 4, -4.5);
            e.mem.set_f32(a + 0x10 + i * 4, 4.5);
        }
        let (lo, hi) = match case.word(0) {
            0 => (-2.25f32, 3.75f32), // contained
            1 => (-5.0f32, 3.0f32),   // min outside
            _ => (-1.0f32, 5.25f32),  // max outside
        };
        for i in 0..4u32 {
            e.mem.set_f32(b + i * 4, lo);
            e.mem.set_f32(b + 0x10 + i * 4, hi);
        }
        vec![a, out, b]
    })
    .run()
    .assert_same();
}

#[test]
fn loaded_area_bound_clear_releases_six_walls_and_list() {
    Diff::new(entry!(
        0x0062_8da0,
        unplaced_a_006::loaded_area_bound_clear(Ptr)
    ))
    .family_with_doubles(&HAVOK)
    .family_with_doubles(&SCENE)
    .setup(|e, _| {
        let log = make_log(e);
        let this = alloc_sentinel(e, 0x30);
        e.register_double(0x0066_b0d0, move |e, a| {
            push_log(e, log, 0xb0d0, a[0], a[1]);
            e.mem.set_u32(a[0], a[1]);
            Ret::default()
        });
        e.register_double(AREA_LIST_TEARDOWN, move |e, a| {
            push_log(e, log, 0x8af0, a[0], 0);
            Ret::default()
        });
        vec![this]
    })
    .goes_by_address(&[0x0043_8af0])
    .run()
    .assert_same();
}

#[test]
fn loaded_area_bound_check_phantoms_warps_outside_layer_1e_actors() {
    Diff::new(entry!(
        0x0062_8df0,
        unplaced_a_006::loaded_area_bound_check_phantoms(Ptr, Ptr, Ptr, u32)
    ))
    .family_with_doubles(&HAVOK)
    .family(&leaf::LEAVES)
    .family_with_doubles(&AI)
    .family_with_doubles(&CELL_REFS)
    .family_with_doubles(&DISPATCH)
    .family_with_doubles(&ENV)
    .family_with_doubles(&SCENE)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let log = make_log(e);
        register_aabb_helpers(e);
        let this = alloc_sentinel(e, 0x20);
        let bounds = setup_bound_queries(e);

        let ref_vt = alloc_sentinel(e, 0x120);
        let f100 = VT_BASE + 0x8c;
        e.mem.set_u32(ref_vt + 0x100, f100);
        e.register(f100, |e, a| e.mem.u32(a[0] + 4).into_ret());

        let objects = alloc_sentinel(e, 0x10);
        if case.word(0) == 0 {
            e.mem.set_u32(objects + 4, 0);
        } else {
            let configs = [
                (2, 0x1e, 1), // no shape
                (1, 0x1e, 2), // no reference
                (0, 0x1e, 1), // inside -> skipped
                (1, 0x05, 1), // wrong layer -> skipped
                (1, 0x1e, 0), // layer 0x1e, slot 0x100 false -> skipped
                (1, 0x1e, 1), // layer 0x1e, slot 0x100 true -> warped!
            ];
            let count = configs.len() as u32;
            let buf = alloc_sentinel(e, count * 4);
            for (i, &(outside, layer, is_actor)) in configs.iter().enumerate() {
                let item = alloc_sentinel(e, 0x40);
                let rf = alloc_sentinel(e, 0x10);
                e.mem.set_u32(rf, ref_vt);
                e.mem.set_u32(rf + 4, is_actor);
                e.mem.set_u32(item + 0x10, u32::from(outside != 2));
                e.mem.set_u32(item + 0x14, layer);
                e.mem
                    .set_u32(item + 0x18, if is_actor == 2 { 0 } else { rf });
                e.mem.set_u32(item + 0x24, outside);
                e.mem.set_u32(buf + (i as u32) * 4, item);
            }
            e.mem.set_u32(objects, buf);
            e.mem.set_u32(objects + 4, count);
        }

        e.register(0x0043_b540, |e, a| e.mem.u32(a[0] + 4).into_ret());
        e.register(0x008c_71b0, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            a[0].into_ret()
        });
        e.register_double(0x0043_b4d0, |e, a| e.mem.u32(a[0]).into_ret());
        e.register(FIND_COLLIDABLE_REF, |e, a| e.mem.u32(a[0] + 8).into_ret());
        e.register_double(0x0062_95e0, move |e, a| {
            push_log(e, log, 0x95e0, a[0], a[1]);
            Ret::default()
        });
        vec![this, bounds, objects, 0x9999]
    })
    .run()
    .assert_same();
}

#[test]
fn set_or_clear_flags_10_sets_and_clears_mask_bits() {
    Diff::new(entry!(
        0x0062_8f30,
        unplaced_a_006::set_or_clear_flags_10(Ptr, u32, u8)
    ))
    .family_with_doubles(&HAVOK)
    .inputs(&[
        Input::Of(&[0x0000_0100, 0x00ff_000f, 0xffff_ffff]),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        let this = alloc_sentinel(e, 0x20);
        e.mem.set_u32(this + 0x10, 0x00aa_0105);
        vec![this, case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn clear_flags_10_clears_only_mask_bits() {
    Diff::new(entry!(
        0x0062_8f70,
        unplaced_a_006::clear_flags_10(Ptr, u32)
    ))
    .family_with_doubles(&HAVOK)
    .inputs(&[Input::Of(&[0, 0x0100, 0x0f0f_0f0f, 0xffff_ffff])])
    .setup(|e, case| {
        let this = alloc_sentinel(e, 0x20);
        e.mem.set_u32(this + 0x10, 0xdead_beef);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

struct WarpBody {
    this: u32,
    reference: u32,
    out: u32,
    peer: u32,
}

fn setup_warp_body(e: &mut Engine, s: u32) -> WarpBody {
    let log = make_log(e);
    map_bound_constants(e, 0xff7f_ffee, 0x7f7f_ffee, 0x3c23_d70a);

    let this = alloc_sentinel(e, 0x20);
    let out = alloc_sentinel(e, 0x20);
    let out_buf = alloc_sentinel(e, 0x40);
    e.mem.set_u32(out, out_buf);
    e.mem.set_u32(out + 4, 0);

    let ref_vt = alloc_sentinel(e, 0x200);
    let f94 = VT_BASE + 0x90;
    let ff4 = VT_BASE + 0x94;
    e.mem.set_u32(ref_vt + 0x94, f94);
    e.mem.set_u32(ref_vt + 0xf4, ff4);

    let col_vt = alloc_sentinel(e, 0x200);
    let f100 = VT_BASE + 0x98;
    let f1d0 = VT_BASE + 0x9c;
    e.mem.set_u32(col_vt + 0x100, f100);
    e.mem.set_u32(col_vt + 0x1d0, f1d0);

    let kind_vt = alloc_sentinel(e, 0x30);
    let f20 = VT_BASE + 0xa0;
    e.mem.set_u32(kind_vt + 0x20, f20);

    let filler_vt = alloc_sentinel(e, 0x50);
    let f3c = VT_BASE + 0xa4;
    e.mem.set_u32(filler_vt + 0x3c, f3c);

    let reference = alloc_sentinel(e, 0x40);
    let other_actor = alloc_sentinel(e, 0x40);
    let collidable = alloc_sentinel(e, 0xc0);
    let kind_obj = alloc_sentinel(e, 0x20);
    let constraint_item = alloc_sentinel(e, 0x20);
    let filler = alloc_sentinel(e, 0x10);
    e.mem.set_u32(reference, ref_vt);
    e.mem.set_u32(collidable, col_vt);
    e.mem
        .set_u32(collidable + 0xb0, if s == 9 { 0 } else { 0x7777_1111 });
    e.mem.set_u32(kind_obj, kind_vt);
    e.mem.set_u32(constraint_item + 0xc, kind_obj);
    e.mem.set_u32(filler, filler_vt);

    e.register_double(f94, move |_, _| filler.into_ret());
    e.register_double(ff4, move |e, a| {
        e.mem.set_f32(a[1] + 0x30, 1.375);
        e.mem.set_f32(a[1] + 0x34, -2.625);
        e.mem.set_f32(a[1] + 0x38, 0.3125);
        Ret::default()
    });
    e.register_double(f100, move |_, _| u32::from(s != 8).into_ret());
    e.register(f1d0, |e, a| {
        e.mem.set_u32(a[0] + 0xb0, 0x7777_3333);
        0x5555_2222u32.into_ret()
    });
    // Grouped bodies exercise each guard on the optional collidable update.
    let mut visited = 0;
    e.register_double(f20, move |_, _| {
        visited += 1;
        if matches!(s, 7..=10) || (s == 2 && visited == 2) {
            3u32
        } else {
            0xb
        }
        .into_ret()
    });
    e.register(f3c, |e, a| {
        // Fractional asymmetric bounds so x87_sub + x87_add depend on rounding mode!
        e.mem.set_f32(a[2] + 8, -0.33333334);
        e.mem.set_f32(a[2] + 0x18, 2.718375);
        Ret::default()
    });

    e.register_double(0x0056_31e0, move |_, _| u32::from(s == 1).into_ret());
    e.register(0x0043_b560, |_, a| a[0].into_ret());
    e.register_double(FIND_COLLIDABLE_REF, move |_, _| {
        if s == 7 { 0 } else { collidable }.into_ret()
    });
    e.register(STACK_TRANSFORM_CONSTRUCT, |e, a| {
        for i in 0..16u32 {
            e.mem.set_u32(a[0] + i * 4, 0);
        }
        a[0].into_ret()
    });
    e.register(0x0047_6a80, |_, a| a[0].into_ret());
    e.register(0x004b_4cf0, |_, a| (a[0] + a[1] * 0x10).into_ret());
    e.register(0x004a_3970, |_, a| a[0].into_ret());
    e.register(0x0047_69c0, |_, _| Ret::default());
    e.register(0x0043_6aa0, |_, a| (a[0] + 0x30).into_ret());
    e.register(0x0045_8620, |e, a| {
        for i in 0..3u32 {
            let w = e.mem.u32(a[1] + i * 4);
            e.mem.set_u32(a[0] + i * 4, w);
        }
        a[0].into_ret()
    });
    e.register(0x0062_96d0, |e, a| {
        e.mem.set_f32(a[3], 4.125);
        e.mem.set_f32(a[3] + 4, -1.625);
        e.mem.set_f32(a[3] + 8, 0.14285715);
        Ret::default()
    });
    e.register(0x0043_9ef0, |e, a| {
        e.mem.set_f32(a[1], 1.125);
        e.mem.set_f32(a[1] + 4, 0.625);
        e.mem.set_f32(a[1] + 8, 0.33333334);
        a[1].into_ret()
    });
    e.register(0x0062_0b80, |_, a| a[0].into_ret());
    e.register_double(0x00c9_c380, move |_, _| {
        match s {
            2 => 3u32,
            11 => 0,
            _ => 1,
        }
        .into_ret()
    });
    e.register_double(0x00c9_c390, move |_, _| constraint_item.into_ret());
    e.register(0x0062_99a0, |e, a| {
        let buf = alloc_sentinel(e, 0x20);
        e.mem.set_u32(a[0], buf);
        e.mem.set_u32(a[0] + 4, 0);
        a[0].into_ret()
    });
    e.register_double(0x00c8_09e0, move |e, a| {
        let buf = e.mem.u32(a[1]);
        e.mem.set_u32(buf, reference);
        e.mem.set_u32(buf + 4, other_actor);
        e.mem.set_u32(a[1] + 4, if s == 10 { 0 } else { 2 });
        Ret::default()
    });
    e.register(0x0043_7c10, |e, a| {
        for i in 0..8u32 {
            e.mem.set_u32(a[0] + i * 4, 0);
        }
        a[0].into_ret()
    });
    e.register(0x0045_89c0, |e, a| {
        for i in 0..4u32 {
            e.mem.set_u32(a[0] + i * 4, a[1]);
        }
        Ret::default()
    });
    e.register_double(0x0062_86d0, move |_, _| filler.into_ret());
    e.register(0x0062_9ab0, |e, a| (e.mem.u32(a[0]) + a[1] * 4).into_ret());
    e.register(0x0046_0140, |_, a| a[0].into_ret());
    e.register(0x007d_6bb0, |_, a| a[0].into_ret());
    e.register(0x004a_51b0, |_, a| (a[0] + a[1] * 4).into_ret());
    e.register(0x0056_0d30, |_, a| (a[0] + a[1] * 4).into_ret());
    e.register(0x0043_9e90, |e, a| {
        for i in 0..3u32 {
            let v = f32::from_bits(x87_store32(x87_add(
                x87_load32(e.mem.u32(a[2] + i * 4)),
                0.5,
            )));
            e.mem.set_f32(a[1] + i * 4, v);
        }
        a[1].into_ret()
    });
    e.register(0x004b_5a80, |_, a| a[0].into_ret());
    e.register(0x0062_99c0, |e, a| {
        let buf = e.mem.u32(a[0]);
        let n = e.mem.u32(a[0] + 4);
        let v = e.mem.u32(a[1]);
        e.mem.set_u32(buf + n * 4, v);
        e.mem.set_u32(a[0] + 4, n + 1);
        Ret::default()
    });
    e.register_double(REFERENCE_SET_POSITION, move |e, a| {
        push_log(e, log, 0x10f0, a[0], e.mem.u32(a[1] + 8));
        Ret::default()
    });
    e.register(0x0055_32a0, |e, a| {
        for i in 0..4u32 {
            e.mem.set_u32(a[0] + i * 4, a[1 + i as usize]);
        }
        a[0].into_ret()
    });
    e.register_double(0x0056_1690, move |e, a| {
        push_log(e, log, 0x1690, a[0], e.mem.u32(a[1] + 8));
        Ret::default()
    });
    e.register_double(0x0056_17c0, move |e, a| {
        push_log(e, log, 0x17c0, a[0], e.mem.u32(a[1] + 8));
        Ret::default()
    });
    e.register(0x0093_1ed0, |e, a| {
        e.mem.set_u32(a[1], 0x8888_9999);
        a[1].into_ret()
    });
    e.register_double(0x00ca_2ad0, move |e, a| {
        push_log(e, log, 0x2ad0, a[0], a[2]);
        Ret::default()
    });
    e.register_double(0x0062_9b40, move |e, a| {
        push_log(e, log, 0x9b40, a[0], 0);
        Ret::default()
    });
    e.register_double(0x00c8_d390, |e, a| {
        e.mem.set_f32(a[1] + 8, -1.7182817);
        e.mem.set_f32(a[1] + 0x18, 3.141875);
        Ret::default()
    });
    e.register(0x0045_87d0, |_, a| Ret {
        st0: x87_load32(x87_mul_store32(a[0], 6.999125f32.to_bits())),
        ..Ret::default()
    });
    e.register(0x0040_8840, |_, a| Ret {
        st0: f64::from(f32::from_bits(a[0]).abs()),
        ..Ret::default()
    });

    // JIP ToggleNoZPosReset seam 00629006: scenarios 4 (None), 5 (Some(0)), 6 (Some(1))
    if matches!(s, 4..=6) {
        e.set_jip_patches(jip_patches::INSTALLED);
        let ans: engine_core::extend::SiteFn = match s {
            4 => |_, _| None,
            5 => |_, _| Some(0),
            _ => |_, _| Some(1),
        };
        e.on_site(SiteSlot::new(Owner::Jip, 0x0062_9006), ans);
    }

    WarpBody {
        this,
        reference,
        out,
        peer: other_actor,
    }
}

#[test]
fn loaded_area_bound_warp_body_covers_jip_seam_group_and_single_x87_paths() {
    Diff::new(entry!(
        0x0062_8f90,
        unplaced_a_006::loaded_area_bound_warp_body(Ptr, u32, u32)
    ))
    .family_with_doubles(&HAVOK)
    .family(&leaf::LEAVES)
    .control_words(ROUNDING_BY_THREAD)
    .family_with_doubles(&AI)
    .family_with_doubles(&CELL_REFS)
    .family_with_doubles(&DISPATCH)
    .family_with_doubles(&ENV)
    .family_with_doubles(&FORMS)
    .family_with_doubles(&PATHING)
    .family_with_doubles(&SCENE)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11])])
    .setup(|e, case| {
        let s = case.word(0);
        let WarpBody {
            this,
            reference,
            out,
            ..
        } = setup_warp_body(e, s);
        vec![this, if s == 0 { 0 } else { reference }, out]
    })
    .run()
    .assert_same();
}

#[test]
fn aabb_include_point_updates_min_and_max() {
    Diff::new(entry!(
        0x0062_9560,
        unplaced_a_006::aabb_include_point(Ptr, u32)
    ))
    .family_with_doubles(&HAVOK)
    .family(&leaf::LEAVES)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(FLOAT_BITS)])
    .setup(|e, case| {
        let this = alloc_sentinel(e, 0x20);
        let point = alloc_sentinel(e, 0x10);
        for (lane, value) in [1.375f32, -4.25, 0.3125, -0.0].into_iter().enumerate() {
            let offset = 4 * lane as u32;
            e.mem.set_f32(this + offset, value - 0.25);
            e.mem.set_f32(this + 0x10 + offset, value + 0.75);
            e.mem
                .set_f32(point + offset, [2.625, -5.875, 0.5, 0.0][lane]);
        }
        e.mem.set_u32(point + 12, case.word(0));
        vec![this, point]
    })
    .run()
    .assert_same();
}

#[test]
fn aabb_set_empty_splats_quieted_highest_and_lowest_globals() {
    Diff::new(entry!(0x0062_95a0, unplaced_a_006::aabb_set_empty(Ptr)))
        .family_with_doubles(&HAVOK)
        .control_words(ROUNDING_BY_THREAD)
        .family_with_doubles(&CELL_REFS)
        .inputs(&[Input::Of(&[0x7f7f_ffee, 0x3fb0_0000, 0x7f80_0001])])
        .setup(|e, case| {
            map_bound_constants(e, 0xff7f_ffee, case.word(0), 0x3c23_d70a);
            let this = alloc_sentinel(e, 0x20);
            e.register(0x0045_89c0, |e, a| {
                for i in 0..4u32 {
                    e.mem.set_u32(a[0] + i * 4, a[1]);
                }
                Ret::default()
            });
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn water_zone_create_allocates_constructs_and_populates_1c() {
    Diff::new(entry!(
        0x0063_1180,
        unplaced_a_006::water_zone_create(Ptr, u32, u32) -> u32
    ))
    .family_with_doubles(&HAVOK)
    .control_words(ROUNDING_BY_THREAD)
    .family_with_doubles(&CRT)
    .family_with_doubles(&MULTIBOUND)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .expect_stops(|case| case.word(0) == 2)
    .setup(|e, case| {
        let log = make_log(e);
        e.map(TES_SINGLETON_GLOBAL, 4);
        let tes = alloc_sentinel(e, 0x80);
        e.mem.set_u32(tes + 0x64, 0x5555_6666);
        e.set_global(TES_SINGLETON_GLOBAL, tes);

        let vt = alloc_sentinel(e, 0x200);
        let f1f4 = VT_BASE + 0xb0;
        e.mem.set_u32(vt + 0x1f4, f1f4);
        let data = alloc_sentinel(e, 0x10);
        e.mem.set_f32(data + 8, 12.375);
        e.register_double(f1f4, move |_, _| data.into_ret());

        let refr = if case.word(0) == 0 {
            0
        } else {
            let r = alloc_sentinel(e, 0x10);
            e.mem.set_u32(r, vt);
            r
        };

        // Even after a failed allocation the factory stores the lookup at zone + 0x1c.
        let fail = case.word(0) == 2;
        e.register_double(0x0040_1000, move |e, a| {
            if fail { 0 } else { alloc_sentinel(e, a[0]) }.into_ret()
        });
        e.register_double(0x0061_fc10, move |e, a| {
            push_log(e, log, 0xfc10, a[1], a[2]);
            a[0].into_ret()
        });
        e.register(0x0070_ec90, |e, a| e.mem.u32(a[0] + 0x64).into_ret());
        e.register_double(LOOKUP_WATER_FOR_REFERENCE, move |e, a| {
            push_log(e, log, 0x59f0, a[0], a[3]);
            0x9988_7766u32.into_ret()
        });
        vec![0x1000, refr, 0x2222]
    })
    .run()
    .assert_same();
}

#[test]
fn water_zone_construct_stores_quieted_height_or_zero() {
    Diff::new(entry!(
        0x0063_1230,
        unplaced_a_006::water_zone_construct(Ptr, u32, u32) -> Ptr
    ))
    .family_with_doubles(&HAVOK)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Flag, Input::Of(FLOAT_BITS)])
    .setup(|e, case| {
        let this = alloc_sentinel(e, 0x20);
        let vt = alloc_sentinel(e, 0x200);
        let f1f4 = VT_BASE + 0xb4;
        e.mem.set_u32(vt + 0x1f4, f1f4);
        let data = alloc_sentinel(e, 0x10);
        e.mem.set_u32(data + 8, case.word(1));
        e.register_double(f1f4, move |_, _| data.into_ret());
        e.register_double(0x0061_fc10, |_, a| a[0].into_ret());

        let refr = if case.word(0) == 0 {
            0
        } else {
            let r = alloc_sentinel(e, 0x10);
            e.mem.set_u32(r, vt);
            r
        };
        vec![this, refr, 0x3333]
    })
    .run()
    .assert_same();
}

#[test]
fn water_listener_remove_zone_clears_all_extra_data_entries_and_removes() {
    Diff::new(entry!(
        0x0063_12d0,
        unplaced_a_006::water_listener_remove_zone(Ptr, u32)
    ))
    .family_with_doubles(&HAVOK)
    .family(&leaf::LEAVES)
    .family_with_doubles(&EXTRA_DATA)
    .family_with_doubles(&SCENE)
    .family_with_doubles(&SCRIPTS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let s = case.word(0);
        let log = make_log(e);
        let this = alloc_sentinel(e, 0x20);
        let obj = alloc_sentinel(e, 0x20);
        let n1 = alloc_sentinel(e, 0x20);
        let n2 = alloc_sentinel(e, 0x20);
        let r2 = alloc_sentinel(e, 0x50);
        e.mem.set_u32(r2 + 0x44, 2); // remaining count for water_zone_has loop!
        e.mem.set_u32(n1 + 0x1c, 0); // null ref -> skipped
        e.mem.set_u32(n1 + 4, n2);
        e.mem.set_u32(n2 + 0x1c, r2);
        e.mem.set_u32(n2 + 4, 0);
        e.mem.set_u32(obj + 0x14, if s == 1 { 0 } else { n1 });

        e.register_double(WATER_ZONE_FIND, move |_, _| {
            if s == 0 { 0 } else { obj }.into_ret()
        });
        e.register(0x0082_5c00, |e, a| e.mem.u32(a[0] + 0x14).into_ret());
        e.register(0x005d_43c0, |_, a| (a[0] + 0x44).into_ret());
        e.register(0x0042_f130, |e, a| {
            u32::from(e.mem.u32(a[0]) > 0).into_ret()
        });
        e.register_double(0x0042_f030, move |e, a| {
            let left = e.mem.u32(a[0]).saturating_sub(1);
            e.mem.set_u32(a[0], left);
            push_log(e, log, 0xf030, a[0], a[1]);
            Ret::default()
        });
        e.register_double(0x0061_fef0, |e, a| e.mem.u32(a[0] + 4).into_ret());
        e.register_double(WATER_ZONE_REMOVE, move |e, a| {
            push_log(e, log, 0x05e0, a[0], a[1]);
            Ret::default()
        });
        vec![this, 0x4242]
    })
    .goes_by_address(&[0x0062_fe80])
    .run()
    .assert_same();
}

#[test]
fn water_listener_prune_contacts_covers_dead_matching_keep_and_x87_distance() {
    Diff::new(entry!(
        0x0063_1370,
        unplaced_a_006::water_listener_prune_contacts(Ptr, u32, u8, u8)
    ))
    .family_with_doubles(&HAVOK)
    .family(&leaf::LEAVES)
    .control_words(ROUNDING_BY_THREAD)
    .family_with_doubles(&CELL_REFS)
    .family_with_doubles(&DISPATCH)
    .family_with_doubles(&DRAW_F)
    .family_with_doubles(&FORMS)
    .family_with_doubles(&MULTIBOUND)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Flag, Input::Flag])
    .setup(|e, case| {
        let s = case.word(0);
        let check_dist = case.word(1);
        let keep = case.word(2);
        let log = make_log(e);

        let ref_vt = alloc_sentinel(e, 0x200);
        let ff8 = VT_BASE + 0xc0;
        let f1d0 = VT_BASE + 0xc4;
        let f1f4 = VT_BASE + 0xc8;
        e.mem.set_u32(ref_vt + 0xf8, ff8);
        e.mem.set_u32(ref_vt + 0x1d0, f1d0);
        e.mem.set_u32(ref_vt + 0x1f4, f1f4);

        let r_dead = alloc_sentinel(e, 0x10);
        let r_alive = alloc_sentinel(e, 0x10);
        let r_second_hi = alloc_sentinel(e, 0x10);
        let r_second_lo = alloc_sentinel(e, 0x10);
        let r_third = alloc_sentinel(e, 0x10);
        for r in [r_dead, r_alive, r_second_hi, r_second_lo, r_third] {
            e.mem.set_u32(r, ref_vt);
        }
        e.mem.set_u32(r_dead + 4, 0);
        e.mem.set_u32(r_alive + 4, 1);
        e.mem.set_f32(r_second_hi + 4, 2.5); // > scaled
        e.mem.set_f32(r_second_lo + 4, 0.125); // <= scaled

        let water_rec = alloc_sentinel(e, 0x10);
        e.mem.set_f32(water_rec + 8, 7.625); // 7.625 * 0.142875 ~= 1.0894

        e.register(f1d0, |e, a| e.mem.u32(a[0] + 4).into_ret());
        e.register(ff8, |e, a| {
            let z = e.mem.u32(a[0] + 4);
            e.mem.set_u32(a[1] + 8, z);
            Ret::default()
        });
        e.register_double(f1f4, move |_, _| water_rec.into_ret());

        // Build 3-node list at this + 0x34: dead, hi-z, lo-z
        let this = alloc_sentinel(e, 0x48);
        let t1 = alloc_sentinel(e, 0xc);
        let t2 = alloc_sentinel(e, 0xc);
        let t3 = alloc_sentinel(e, 0xc);
        e.mem.set_u32(t1, r_dead);
        e.mem.set_u32(t1 + 4, r_second_hi);
        e.mem.set_u32(t1 + 8, r_third);
        e.mem.set_u32(t2, r_alive);
        e.mem.set_u32(t2 + 4, r_second_hi);
        e.mem.set_u32(t2 + 8, r_third);
        e.mem.set_u32(t3, r_alive);
        e.mem.set_u32(t3 + 4, r_second_lo);
        e.mem.set_u32(t3 + 8, r_third);

        let n1 = alloc_sentinel(e, 0xc);
        let n2 = alloc_sentinel(e, 0xc);
        let n3 = alloc_sentinel(e, 0xc);
        e.mem.set_u32(n1, n2);
        e.mem.set_u32(n1 + 8, t1);
        e.mem.set_u32(n2, n3);
        e.mem.set_u32(n2 + 8, t2);
        e.mem.set_u32(n3, 0);
        e.mem.set_u32(n3 + 8, t3);

        e.mem.set_u32(this + 0x34, if s == 0 { 0 } else { n1 });

        e.register(0x007b_52d0, |e, a| e.mem.u32(a[1]).into_ret());
        e.register(0x0063_17a0, |_, a| (a[1] + 8).into_ret());
        e.register_double(WATER_PAIR_TAKE_BACK, move |e, a| {
            push_log(e, log, 0xfc70, a[0], a[1]);
            Ret::default()
        });
        e.register_double(0x0049_c5d0, move |e, a| {
            let node = e.mem.u32(a[1]);
            let mut link = a[0];
            while e.mem.u32(link) != node {
                link = e.mem.u32(link);
                assert_ne!(link, 0);
            }
            e.mem.set_u32(link, e.mem.u32(node));
            push_log(e, log, 0xc5d0, a[0], node);
            Ret::default()
        });
        e.register_double(0x0040_1030, move |e, a| {
            push_log(e, log, 0x1030, a[0], 0);
            Ret::default()
        });
        e.register(0x0043_7c10, |e, a| {
            for i in 0..8u32 {
                e.mem.set_u32(a[0] + i * 4, 0);
            }
            a[0].into_ret()
        });
        e.register(0x0056_0d30, |_, a| (a[0] + a[1] * 4).into_ret());
        e.register(0x004a_3e90, |_, a| {
            let v = f32::from_bits(a[0]);
            Ret {
                st0: x87_load32(x87_mul_store32(v.to_bits(), 0.142875f32.to_bits())),
                ..Ret::default()
            }
        });

        let matching = match s {
            1 => 0,
            2 => r_alive,
            3 => r_third,
            _ => 0x9999_8888,
        };
        vec![this, matching, check_dist, keep]
    })
    .goes_by_address(&[0x0062_fc70])
    .run()
    .assert_same();
}

#[test]
fn ni_pointer_list_push_front_covers_null_source_empty_and_existing_head() {
    Diff::new(entry!(
        0x0063_1540,
        unplaced_a_006::ni_pointer_list_push_front(Ptr, Ptr)
    ))
    .family_with_doubles(&HAVOK)
    .family_with_doubles(&AI)
    .family_with_doubles(&CRT)
    .family_with_doubles(&FORMS)
    .family_with_doubles(&SCENE)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .expect_stops(|case| case.word(0) == 3)
    .setup(|e, case| {
        let log = make_log(e);
        let this = alloc_sentinel(e, 8);
        let source = alloc_sentinel(e, 4);
        match case.word(0) {
            0 => {
                e.mem.set_u32(this, 0x1111);
                e.mem.set_u32(source, 0);
            }
            1 => {
                e.mem.set_u32(this, 0);
                e.mem.set_u32(this + 4, 0x2222);
                e.mem.set_u32(source, 0x3333);
            }
            _ => {
                e.mem.set_u32(this, 0x1111);
                e.mem.set_u32(this + 4, 0x2222);
                e.mem.set_u32(source, 0x3333);
            }
        }
        e.register(0x0082_2510, |e, a| {
            u32::from(e.mem.u32(a[0]) == a[1]).into_ret()
        });
        e.register(0x0052_aa80, |e, a| {
            u32::from(e.mem.u32(a[0]) != a[1]).into_ret()
        });
        let fail = case.word(0) == 3;
        e.register_double(0x0040_1000, move |e, a| {
            if fail { 0u32 } else { alloc_sentinel(e, a[0]) }.into_ret()
        });
        e.register(HISTORY_NODE_CONSTRUCT, |e, a| {
            let cur = e.mem.u32(a[1]);
            e.mem.set_u32(a[0], cur);
            a[0].into_ret()
        });
        e.register_double(0x006e_5cc0, move |e, a| {
            let v = e.mem.u32(a[1]);
            e.mem.set_u32(a[0], v);
            push_log(e, log, 0x5cc0, a[0], v);
            Ret::default()
        });
        vec![this, source]
    })
    .goes_by_address(&[0x0063_17f0])
    .run()
    .assert_same();
}

#[test]
fn blend_setting_destruct_unregisters_and_destroys_base() {
    Diff::new(entry!(
        0x0063_2f90,
        unplaced_a_006::blend_setting_destruct(Ptr)
    ))
    .family_with_doubles(&HAVOK)
    .family_with_doubles(&MAGIC)
    .setup(|e, _| {
        let log = make_log(e);
        let this = alloc_sentinel(e, 0x10);
        let col_vt = alloc_sentinel(e, 0x20);
        let f8 = VT_BASE + 0xd0;
        e.mem.set_u32(col_vt + 8, f8);
        let col = alloc_sentinel(e, 0x10);
        e.mem.set_u32(col, col_vt);

        e.register_double(BLEND_SETTING_COLLECTION, move |_, _| col.into_ret());
        e.register_double(f8, move |e, a| {
            push_log(e, log, 0x8, a[0], a[1]);
            Ret::default()
        });
        e.register_double(0x0040_4950, move |e, a| {
            push_log(e, log, 0x4950, a[0], 0);
            Ret::default()
        });
        vec![this]
    })
    .goes_by_address(&[0x0063_2e20])
    .run()
    .assert_same();
}

#[test]
fn blend_setting_construct_initializes_base_vtable_and_registers() {
    Diff::new(entry!(
        0x0063_3000,
        unplaced_a_006::blend_setting_construct(Ptr, u32, u32) -> Ptr
    ))
    .family_with_doubles(&HAVOK)
    .family_with_doubles(&MAGIC)
    .inputs(&[
        Input::Of(&[0x1111_2222, 0x3333_4444]),
        Input::Of(&[0, 0x5555_6666]),
    ])
    .setup(|e, case| {
        let log = make_log(e);
        let this = alloc_sentinel(e, 0x14);
        let col_vt = alloc_sentinel(e, 0x20);
        let f4 = VT_BASE + 0xd4;
        e.mem.set_u32(col_vt + 4, f4);
        let col = alloc_sentinel(e, 0x10);
        e.mem.set_u32(col, col_vt);

        e.register_double(0x0040_4920, move |e, a| {
            e.mem.set_u32(a[0] + 4, a[2]);
            e.mem.set_u32(a[0] + 8, a[1]);
            push_log(e, log, 0x4920, a[1], a[2]);
            a[0].into_ret()
        });
        e.register_double(BLEND_SETTING_COLLECTION, move |_, _| col.into_ret());
        e.register_double(f4, move |e, a| {
            push_log(e, log, 0x4, a[0], a[1]);
            Ret::default()
        });
        vec![this, case.word(0), case.word(1)]
    })
    .goes_by_address(&[0x0063_2e20])
    .run()
    .assert_same();
}
