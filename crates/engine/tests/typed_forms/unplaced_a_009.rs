//! Differential tests for `forms::unplaced_a_009` (batch `unplaced-a-009`).

use engine_core::extend::{jip_patches, Owner, SiteSlot};
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::typed::leaf;
use engine_typed::ai::AI;
use engine_typed::cell_refs::CELL_REFS;
use engine_typed::crt::CRT;
use engine_typed::draw_f::DRAW_F;
use engine_typed::extra_data::EXTRA_DATA;
use engine_typed::forms::{unplaced_a_009, FORMS};
use engine_typed::game_update::GAME_UPDATE;
use engine_typed::magic::MAGIC;
use engine_typed::multibound::MULTIBOUND;
use engine_typed::pathing::PATHING;

const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];

trait ActorValueCases {
    fn actor_values(self) -> Diff;
}

impl ActorValueCases for Diff {
    fn actor_values(self) -> Diff {
        self.family(&FORMS)
            .family(&GAME_UPDATE)
            .family(&MAGIC)
            .control_words(ROUNDING_BY_THREAD)
    }
}

fn alloc_sentinel(e: &mut Engine, size: u32) -> u32 {
    let p = e.mem.alloc(size);
    e.mem.write(p, &vec![0x6b; size as usize]);
    p
}

/// Maps an `ActorValueOwner` with vtable slot `0xc` returning `value`, and maps zero-flag
/// `ActorValueInfo` entries at `0x011d_61c8` so native `0066ef50`/`0066ef20`/`0066f190`/`00406d70`
/// run without stand-ins.
fn setup_av_owner(e: &mut Engine, value: f64) -> u32 {
    const VTABLE: u32 = 0x0500_0000;
    const SLOT_0C: u32 = 0x0500_0100;
    e.map(VTABLE, 0x1000);
    e.put_vtable(VTABLE, &[0, 0, 0, SLOT_0C]);
    e.register_double(SLOT_0C, move |_, _| value.into_ret());
    e.map(0x011d_6000, 0x1000);
    let info = e.mem.alloc(0x50);
    e.mem.write(info, &[0u8; 0x50]);
    for i in 0..0x4du32 {
        e.mem.set_u32(0x011d_61c8 + i * 4, info);
    }
    let owner = alloc_sentinel(e, 0x20);
    e.mem.set_u32(owner, VTABLE);
    owner
}

/// Maps the real `.rdata` float/double constants and game-setting pages used by `forms::unplaced_a_009`.
fn map_constants_and_settings(e: &mut Engine) {
    e.map(0x0101_1000, 0x2000); // 01011590, 01012058, 01012060, 01012070
    e.map(0x0101_6000, 0x4000); // 010162c0, 01016408, 01016410, 01016970, 01017a40, 01019f08
    e.map(0x0102_0000, 0x1000); // 01020758
    e.map(0x0103_5000, 0x1000); // 010356d8
    e.map(0x0105_0000, 0x2000); // 01050ff8, 01051678
    e.map(0x0119_b000, 0x1000); // 0119b144, 0119b17c, 0119b194, 0119b1ac
    e.map(0x011c_c000, 0x9000); // game settings 011ccfe4..011d4200
    e.map(0x011d_e000, 0x1000); // player pointer 011dea3c
    e.map(0x0120_2000, 0x1000); // empty setting scratch 01202800

    e.mem.set_f64(0x0101_1590, 2.0);
    e.mem.set_f64(0x0101_2060, 0.0);
    e.mem.set_f64(0x0101_2070, 1.0);
    e.mem.set_f32(0x0101_62c0, 2.0);
    e.mem.set_u64(0x0101_6408, 0x3f84_7ae1_4000_0000);
    e.mem.set_f32(0x0101_6410, 100.0);
    e.mem.set_f32(0x0101_6970, f32::MAX);
    e.mem.set_f64(0x0101_7a40, 100.0);
    e.mem.set_f64(0x0102_0758, 10.0);
    e.mem.set_f64(0x0103_56d8, 24.0);
    e.mem.set_f32(0x0105_0ff8, 1.25);
    e.mem.set_u64(0x0105_1678, 0x3ff4_cccc_cccc_cccd); // 1.3
    e.mem.set_cstr(0x0101_2058, b"%s %s");
    e.mem.set_cstr(0x0101_9f08, b"%s");

    // Populate distinct fractional float settings at `setting + 4`.
    let float_settings: &[(u32, f32)] = &[
        (0x011c_cfe4, 0.375),
        (0x011c_d014, 1.25),
        (0x011c_d080, 3.7),
        (0x011c_d08c, 0.425),
        (0x011c_d120, 4.625),
        (0x011c_d12c, 0.55),
        (0x011c_d148, 1.35),
        (0x011c_d1d4, 0.225),
        (0x011c_d1e0, 0.675),
        (0x011c_d228, 2.125),
        (0x011c_d240, 3.375),
        (0x011c_d258, 1.875),
        (0x011c_d270, 5.25),
        (0x011c_d27c, 2.75),
        (0x011c_d2d0, 4.125),
        (0x011c_d2dc, 0.45),
        (0x011c_d2e8, 0.825),
        (0x011c_d304, 1.375),
        (0x011c_d310, 0.625),
        (0x011c_d360, 1.625),
        (0x011c_d438, 2.875),
        (0x011c_d48c, -3.25),
        (0x011c_d4d8, 0.875),
        (0x011c_d544, 6.125),
        (0x011c_d550, 7.375),
        (0x011c_d5a4, 1.125),
        (0x011c_d638, 12.625),
        (0x011c_d6e4, 3.375),
        (0x011c_d774, 0.325),
        (0x011c_d7b0, 4.75),
        (0x011c_d7bc, 0.925),
        (0x011c_d7d8, 150.5),
        (0x011c_d7e4, -0.35),
        (0x011c_d7f0, 0.85),
        (0x011c_d890, 1.45),
        (0x011c_d89c, 0.75),
        (0x011c_d8a8, 0.65),
        (0x011c_d8e4, 0.725),
        (0x011c_d974, 18.25),
        (0x011c_da04, 0.575),
        (0x011c_da10, 2.375),
        (0x011c_da40, 85.75),
        (0x011c_da70, 6.375),
        (0x011c_da88, 2.45),
        (0x011c_dadc, 3.125),
        (0x011c_db0c, 42.625),
        (0x011c_db48, 2.375),
        (0x011c_db84, 5.125),
        (0x011c_dbd4, 0.275),
        (0x011c_dbf8, 0.925),
        (0x011c_dc10, 0.175),
        (0x011c_dc28, 0.625),
        (0x011c_dc74, 14.375),
        (0x011c_dc80, 0.225),
        (0x011c_dcbc, 1.625),
        (0x011c_dd00, 9.75),
        (0x011c_dd18, 0.425),
        (0x011c_dd54, 4.875),
        (0x011c_dd9c, 28.5),
        (0x011c_ddc4, 0.475),
        (0x011c_ddec, 3.625),
        (0x011c_de08, 150.25),
        (0x011c_dea4, 7.625),
        (0x011c_dec8, 0.375),
        (0x011c_dee0, 65.125),
        (0x011c_deec, 0.275),
        (0x011c_def8, 11.75),
        (0x011c_df04, 4.25),
        (0x011c_df38, 1.875),
        (0x011c_dfa8, 2.625),
        (0x011c_dfc0, 0.525),
        (0x011c_dffc, 5.25),
        (0x011c_e018, 5.375),
        (0x011c_e024, 0.875),
        (0x011c_e2c0, 1.15),
        (0x011c_ece8, 0.525),
        (0x011c_eef0, 0.65),
        (0x011c_f21c, 1.35),
        (0x011c_f350, 0.475),
        (0x011c_f6c0, 0.825),
        (0x011c_f810, 0.625),
        (0x011c_fbf0, 1.175),
        (0x011d_1674, 1.85),
        (0x011d_17d0, 0.95),
        (0x011d_1854, 0.75),
        (0x011d_1a54, 2.15),
    ];
    for &(addr, val) in float_settings {
        e.mem.set_f32(addr + 4, val);
    }

    // Integer settings at `setting + 4`.
    for &(addr, val) in &[
        (0x011c_d13c, 3i32),
        (0x011c_d4c0, 2),
        (0x011c_d8c0, 17),
        (0x011c_f888, 6),
    ] {
        e.mem.set_i32(addr + 4, val);
    }
}

#[test]
fn random_hour_in_range_wraps_across_midnight() {
    const HOURS_A: &[u32] = &[
        21.375f32.to_bits(),
        6.125f32.to_bits(),
        23.7f32.to_bits(),
        0x7f80_0001, // sNaN
    ];
    const HOURS_B: &[u32] = &[4.625f32.to_bits(), 17.875f32.to_bits(), 21.375f32.to_bits()];
    Diff::new(entry!(
        0x0064_29e0,
        unplaced_a_009::random_hour_in_range(f32, f32) -> f32
    ))
    .family_with_doubles(&FORMS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[
        Input::Of(HOURS_A),
        Input::Of(HOURS_B),
        Input::Of(&[0, 1]), // deterministic midpoint or near-high fraction
    ])
    .setup(|e, case| {
        map_constants_and_settings(e);
        let bias = case.word(2);
        e.register_double(0x0047_6b70, move |e, a| {
            if bias != 0 {
                e.set_global(0x0103_56d8, 23.5f64);
            }
            let lo = f64::from(f32::from_bits(a[0]));
            let hi = f64::from(f32::from_bits(a[1]));
            let t = if bias == 0 { 0.375 } else { 0.875 };
            let r = (lo + (hi - lo) * t) as f32;
            f64::from(r).into_ret()
        });
        vec![case.word(0), case.word(1)]
    })
    .allow_nan_payloads()
    .run()
    .assert_same();
}

#[test]
fn calculate_weighted_score_covers_skip_and_active_terms() {
    Diff::new(entry!(
        0x0064_2a60,
        unplaced_a_009::calculate_weighted_score(
            i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, u8
        ) -> i32
    ))
    .family(&FORMS)
    .family(&GAME_UPDATE)
    .family(&CRT)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Flag, Input::Of(&[1, 7, (-3i32) as u32])])
    .setup(|e, case| {
        map_constants_and_settings(e);
        let lvl = case.word(1);
        vec![13, lvl, 5, 9, 4, 6, 3, 11, 2, 17, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn calculate_detection_base_exercises_all_branches_and_rounding() {
    const DISTANCES: &[u32] = &[12.375f32.to_bits(), 149.75f32.to_bits(), 250.5f32.to_bits()];
    Diff::new(entry!(
        0x0064_2bc0,
        unplaced_a_009::calculate_detection_base(
            i32, i32, f32, i32, i32, u8, u8, u8, i32, i32, u8
        ) -> i32
    ))
    .family(&FORMS)
    .family(&GAME_UPDATE)
    .family(&DRAW_F)
    .family(&CRT)
    .family(&leaf::LEAVES)
    .translation_calls_plainly(&[0x00ec_9b5d, 0x00ec_9d22, 0x00ed_2720])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[
        Input::Of(&[0, 1]),       // sign_word positive or 0
        Input::Of(DISTANCES),     // distance
        Input::Of(&[0, 1]),       // flags + long_range
        Input::Of(&[0, 1, 7]),    // product_factor
        Input::Of(&[15, 0, 205]), // The integer percent quotient becomes 0, 1 or -1.
    ])
    .setup(|e, case| {
        map_constants_and_settings(e);
        let sign_word = case.word(0);
        let dist = case.word(1);
        let f = case.word(2);
        let pf = case.word(3);
        let held = if pf == 0 { 0 } else { 3 };
        if pf == 1 {
            // Craft sum strictly between 0 and 1.
            e.mem.set_f32(0x011c_d7e4 + 4, 0.35);
            e.mem.set_f32(0x011c_e024 + 4, 0.05);
            e.mem.set_f32(0x011c_d08c + 4, 0.02);
        }
        vec![
            7,
            sign_word,
            dist,
            case.word(4),
            4,
            f,
            f ^ 1,
            f,
            pf,
            held,
            f,
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn divide_above_threshold_handles_below_above_and_nan() {
    const THRESH_VALS: &[u32] = &[
        1.125f32.to_bits(),
        3.375f32.to_bits(),
        14.625f32.to_bits(),
        (-5.25f32).to_bits(),
        0x7f80_0001, // sNaN
    ];
    Diff::new(entry!(
        0x0064_2e80,
        unplaced_a_009::divide_above_threshold(f32) -> i32
    ))
    .family(&FORMS)
    .family(&GAME_UPDATE)
    .family(&CRT)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(THRESH_VALS)])
    .setup(|e, case| {
        map_constants_and_settings(e);
        vec![case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn calculate_detection_level_writes_three_outputs_across_modes() {
    Diff::new(entry!(
        0x0064_2ed0,
        unplaced_a_009::calculate_detection_level(
            i32, i32, i32, i32, f32, i32, i32, u8, i32, u8, u8, u8, u8, u8, i32, i32, u8, u8,
            i32, Ptr, Ptr, Ptr, i32, i32, i32
        ) -> i32
    ))
    .family(&FORMS)
    .family(&GAME_UPDATE)
    .family(&MULTIBOUND)
    .family(&DRAW_F)
    .family(&CRT)
    .family(&leaf::LEAVES)
    .translation_calls_plainly(&[0x00ec_9b5d, 0x00ec_9d22, 0x00ed_2720])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[
        Input::Of(&[0, 1, 2]),       // mode: 0 (neither), 1, 2 (== 2.0)
        Input::Flag,                 // zero_multiplier & long_range & flag_c
        Input::Of(&[1, 4]),          // count: <=1 vs >1
        Input::Of(&[0, 1, 2, 3, 4]), // percent, flags and final minimum
    ])
    .setup(|e, case| {
        map_constants_and_settings(e);
        let out_a = alloc_sentinel(e, 4);
        let out_b = alloc_sentinel(e, 4);
        let out_c = alloc_sentinel(e, 4);
        let mode = case.word(0);
        let flag = case.word(1);
        let count = case.word(2);
        let variant = case.word(3);
        let sign_word = u32::from(mode != 2 && variant != 1);
        let percent = if variant == 0 { 15 } else { 0 };
        let active = u32::from(variant != 2);
        // Beyond both ranges the power vanishes. Isolate the signed lower limit.
        let distance = if variant >= 3 {
            e.mem
                .set_f32(0x011c_d7e4 + 4, if variant == 3 { 0.375 } else { -0.375 });
            e.mem.set_f32(0x011c_da04 + 4, 0.0);
            310.375f32
        } else {
            31.375f32
        };
        vec![
            7,                  // tenths
            11,                 // base
            sign_word,          // sign_word
            5,                  // multiplier
            distance.to_bits(), // distance
            6,                  // added
            percent,            // percent
            flag,               // zero_multiplier
            8,                  // scaled
            active,             // flag_a
            active,             // flag_b
            flag,               // flag_c
            flag ^ 1,           // flag_d
            active,             // flag_e
            3,                  // product_factor
            count,              // count
            flag,               // long_range
            active,             // flag_f
            mode,               // mode
            out_a,              // out_first
            out_b,              // out_second
            out_c,              // out_third
            2,                  // subtract_a
            5,                  // subtract_b
            1,                  // subtract_c
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn calculate_pickpocket_chance_clamps_low_mid_and_high() {
    const PICK_FLOATS: &[u32] = &[
        1.375f32.to_bits(),
        (-7.625f32).to_bits(),
        0x7f80_0001, // sNaN
    ];
    Diff::new(entry!(
        0x0064_3400,
        unplaced_a_009::calculate_pickpocket_chance(i32, i32, f32) -> i32
    ))
    .family(&FORMS)
    .family(&GAME_UPDATE)
    .family(&CRT)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[
        Input::Of(&[(-40i32) as u32, 25, 200]),
        Input::Of(PICK_FLOATS),
    ])
    .setup(|e, case| {
        map_constants_and_settings(e);
        vec![case.word(0), 13, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn calculate_level_scaled_half_matches_x87() {
    Diff::new(entry!(
        0x0064_34f0,
        unplaced_a_009::calculate_level_scaled_half(i32, u32) -> f32
    ))
    .family(&FORMS)
    .family(&GAME_UPDATE)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 7, 23, (-5i32) as u32])])
    .setup(|e, case| {
        map_constants_and_settings(e);
        vec![case.word(0), 0xdead_beef]
    })
    .run()
    .assert_same();
}

#[test]
fn pick_range_table_values_samples_row_into_outputs() {
    Diff::new(entry!(
        0x0064_3540,
        unplaced_a_009::pick_range_table_values(i32, Ptr, Ptr)
    ))
    .family_with_doubles(&FORMS)
    .family(&GAME_UPDATE)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        map_constants_and_settings(e);
        // Row 0: normal range; Row 1: wraps across midnight.
        let s = |e: &mut Engine, val: f32| {
            let p = alloc_sentinel(e, 8);
            e.mem.set_f32(p + 4, val);
            p
        };
        let row0 = [s(e, 6.25), s(e, 14.75), s(e, 1.375), s(e, 9.625)];
        let row1 = [s(e, 22.125), s(e, 3.875), s(e, -4.375), s(e, 2.625)];
        for (i, &ptr) in row0.iter().enumerate() {
            e.mem.set_u32(0x011c_d680 + 4 * i as u32, ptr);
        }
        for (i, &ptr) in row1.iter().enumerate() {
            e.mem.set_u32(0x011c_d680 + 0x10 + 4 * i as u32, ptr);
        }
        e.register(0x0047_6b70, |_, a| {
            let lo = f64::from(f32::from_bits(a[0]));
            let hi = f64::from(f32::from_bits(a[1]));
            f64::from((lo + (hi - lo) * 0.625) as f32).into_ret()
        });
        let hour = alloc_sentinel(e, 4);
        let value = alloc_sentinel(e, 4);
        vec![case.word(0), hour, value]
    })
    .run()
    .assert_same();
}

#[test]
fn calculate_spread_amount_uses_both_kind_tables() {
    Diff::new(entry!(
        0x0064_35c0,
        unplaced_a_009::calculate_spread_amount(i32, i32) -> f32
    ))
    .family_with_doubles(&FORMS)
    .family(&GAME_UPDATE)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[1, 9, 25]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        map_constants_and_settings(e);
        let s = |e: &mut Engine, val: f32| {
            let p = alloc_sentinel(e, 8);
            e.mem.set_f32(p + 4, val);
            p
        };
        let a0 = s(e, 1.375);
        let a1 = s(e, 2.625);
        let b0 = s(e, 0.425);
        let b1 = s(e, 0.875);
        e.mem.set_u32(0x0119_b194, a0);
        e.mem.set_u32(0x0119_b198, a1);
        e.mem.set_u32(0x0119_b1ac, b0);
        e.mem.set_u32(0x0119_b1b0, b1);
        e.register(0x0047_6b70, |_, a| {
            let lo = f64::from(f32::from_bits(a[0]));
            let hi = f64::from(f32::from_bits(a[1]));
            f64::from((lo + (hi - lo) * 0.375) as f32).into_ret()
        });
        vec![case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

fn setup_actor_owner(e: &mut Engine, first: bool, second: bool, level: u16, av7: f32) -> u32 {
    let actor = alloc_sentinel(e, 0x100);
    let owner = actor + 0xa4;
    let vt_actor = e.mem.alloc(0x400);
    let vt_owner = e.mem.alloc(0x40);
    e.mem.set_u32(vt_actor + 0x218, 0x00ff_5218);
    e.mem.set_u32(vt_actor + 0x360, 0x00ff_5360);
    e.mem.set_u32(vt_owner + 0x20, 0x00ff_5020);
    e.mem.set_u32(vt_owner + 0x28, 0x00ff_5028);
    e.mem.set_u32(actor, vt_actor);
    e.mem.set_u32(owner, vt_owner);
    e.register_double(0x00ff_5218, move |_, _| u32::from(first).into_ret());
    e.register_double(0x00ff_5360, move |_, _| u32::from(second).into_ret());
    e.register_double(0x00ff_5020, move |_, _| f64::from(av7).into_ret());
    let mut level_read = false;
    e.register_double(0x00ff_5028, move |_, a| {
        assert_eq!(a, &[owner]);
        let value = if level_read { level + 2 } else { level };
        level_read = true;
        (0xcafe_0000u32 | u32::from(value)).into_ret()
    });
    owner
}

#[test]
fn av_derive_health_and_fatigue_and_helpers_cover_all_actor_modes() {
    // Exercise player, NPC override, ordinary NPC and owner without an actor.
    let actor_setup = |npc_fn: u32| {
        move |e: &mut Engine, case: &Case| {
            map_constants_and_settings(e);
            let mode = case.word(0);
            let (first, second, level, test_val) = match mode {
                0 => (false, true, 5u16, 0u32), // PC with level > 0
                1 => (false, true, 0u16, 0u32), // PC with level == 0
                2 => (true, false, 3u16, 1u32), // NPC with override count
                3 => (true, false, 3u16, 0u32), // NPC without override
                5 => (false, true, 3u16, 1u32),
                6 => (true, true, 3u16, 1u32),
                _ => (false, false, 0u16, 0u32),
            };
            let owner = setup_actor_owner(e, first, second, level, 7.25);
            e.register_double(0x0087_f4e0, move |_, _| test_val.into_ret());
            e.register(0x0041_81e0, |_, a| (a[0] + 0x10).into_ret());
            e.register(npc_fn, |_, _| 215u32.into_ret());
            vec![owner, case.word(1)]
        }
    };
    let actor_inputs = &[
        Input::Of(&[0, 1, 2, 3, 4, 5, 6]), // mode
        Input::Of(&const { [6.375f32.to_bits(), 9.125f32.to_bits()] }),
    ];
    Diff::new(entry!(0x0064_36c0, unplaced_a_009::calculate_actor_health_value(u32, f32) -> f32))
        .family_with_doubles(&FORMS)
        .family(&GAME_UPDATE)
        .family_with_doubles(&AI)
        .family_with_doubles(&EXTRA_DATA)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(actor_inputs)
        .setup(actor_setup(0x0060_3fc0))
        .run()
        .assert_same();
    Diff::new(entry!(0x0064_3870, unplaced_a_009::calculate_actor_fatigue_value(u32, f32) -> f32))
        .family_with_doubles(&FORMS)
        .family(&GAME_UPDATE)
        .family_with_doubles(&AI)
        .family_with_doubles(&EXTRA_DATA)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(actor_inputs)
        .setup(actor_setup(0x0060_40d0))
        .run()
        .assert_same();
    let derive_setup = |e: &mut Engine, case: &Case| {
        map_constants_and_settings(e);
        let owner = setup_actor_owner(e, false, true, 4, f32::from_bits(case.word(0)));
        e.register(0x0066_f190, |_, a| {
            f64::from(f32::from_bits(a[1])).into_ret()
        });
        e.register(0x0087_f4e0, |_, _| 0u32.into_ret());
        vec![owner, 7]
    };
    let derive_inputs = &[Input::Of(
        &const { [5.625f32.to_bits(), 8.875f32.to_bits()] },
    )];
    Diff::new(entry!(0x0064_3670, unplaced_a_009::av_derive_health(u32, u32) -> f32))
        .family_with_doubles(&FORMS)
        .family(&GAME_UPDATE)
        .family_with_doubles(&AI)
        .family_with_doubles(&EXTRA_DATA)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(derive_inputs)
        .setup(derive_setup)
        .run()
        .assert_same();
    Diff::new(entry!(0x0064_3820, unplaced_a_009::av_derive_fatigue(u32, u32) -> f32))
        .family_with_doubles(&FORMS)
        .family(&GAME_UPDATE)
        .family_with_doubles(&AI)
        .family_with_doubles(&EXTRA_DATA)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(derive_inputs)
        .setup(derive_setup)
        .run()
        .assert_same();
}

#[test]
fn av_derive_linear_constant_table_unarmed_and_skill_callbacks() {
    // 006439d0 & 00643a10 & 00643b10
    let derived_setup = |e: &mut Engine, case: &Case| {
        map_constants_and_settings(e);
        let val = f64::from(f32::from_bits(case.word(0)));
        let owner = setup_av_owner(e, val);
        vec![owner, 0]
    };
    let derived_inputs = &[Input::Of(
        &const { [3.375f32.to_bits(), 7.625f32.to_bits(), 0.15f32.to_bits()] },
    )];
    Diff::new(entry!(0x0064_39d0, unplaced_a_009::av_derive_crit_chance(u32, u32) -> f32))
        .actor_values()
        .inputs(derived_inputs)
        .setup(derived_setup)
        .run()
        .assert_same();
    Diff::new(entry!(0x0064_3a10, unplaced_a_009::av_derive_carry_weight(u32, u32) -> f32))
        .actor_values()
        .inputs(derived_inputs)
        .setup(derived_setup)
        .run()
        .assert_same();
    Diff::new(entry!(0x0064_3b10, unplaced_a_009::av_derive_ap_linear(u32, u32) -> f32))
        .actor_values()
        .inputs(derived_inputs)
        .setup(derived_setup)
        .run()
        .assert_same();

    // 00643a50
    Diff::new(entry!(
        0x0064_3a50,
        unplaced_a_009::av_derive_constant_setting(u32, u32) -> f32
    ))
    .family(&FORMS)
    .family(&GAME_UPDATE)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(
        &const {
            [
                6.375f32.to_bits(),
                (-2.125f32).to_bits(),
                0x7f80_0001, // sNaN
            ]
        },
    )])
    .setup(|e, case| {
        map_constants_and_settings(e);
        e.mem.set_u32(0x011c_da70 + 4, case.word(0));
        vec![0x4000, 0x11]
    })
    .run()
    .assert_same();

    // 00643a70 (all 5 jump table cases 6..=10 plus out-of-range 5 and 11)
    Diff::new(entry!(
        0x0064_3a70,
        unplaced_a_009::av_derive_endurance_table(u32, u32) -> f32
    ))
    .family(&FORMS)
    .family(&GAME_UPDATE)
    .family(&MAGIC)
    .family(&CRT)
    .family(&leaf::LEAVES)
    .translation_calls_plainly(&[0x00ed_4563])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[5, 6, 7, 8, 9, 10, 11])])
    .setup(|e, case| {
        map_constants_and_settings(e);
        e.mem.set_u32(0x011c_2408, 0x173f);
        let av = case.word(0);
        let owner = setup_av_owner(e, f64::from(av) + 0.375);
        vec![owner, 7]
    })
    .run()
    .assert_same();

    // 00643b50 (index != 0x11, index == 0x11 with positive, negative, and NaN)
    Diff::new(entry!(
        0x0064_3b50,
        unplaced_a_009::av_derive_unarmed_damage(u32, i32) -> f32
    ))
    .family(&FORMS)
    .family(&GAME_UPDATE)
    .family(&MAGIC)
    .family(&CRT)
    .family(&leaf::LEAVES)
    .translation_calls_plainly(&[0x00ed_4563])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[
        Input::Of(&[0x10, 0x11]),
        Input::Of(&const { [6.375f32.to_bits(), (-4.25f32).to_bits(), 0x7fc0_0001] }),
    ])
    .setup(|e, case| {
        map_constants_and_settings(e);
        // The NaN case sets errno in the CRT thread block.
        super::crt_thread(e);
        e.mem.set_u32(0x011c_2408, 0x173f);
        let val = f64::from(f32::from_bits(case.word(1)));
        let owner = setup_av_owner(e, val);
        vec![owner, case.word(0)]
    })
    .allow_nan_payloads()
    .run()
    .assert_same();

    // 00643bd0
    Diff::new(entry!(
        0x0064_3bd0,
        unplaced_a_009::av_derive_skill_direct(u32, u32) -> f32
    ))
    .family(&FORMS)
    .family(&GAME_UPDATE)
    .family(&CELL_REFS)
    .family(&MAGIC)
    .family(&CRT)
    .family(&leaf::LEAVES)
    .translation_calls_plainly(&[0x00ed_4563])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(
        &const { [17.375f32.to_bits(), 0.125f32.to_bits()] },
    )])
    .setup(|e, case| {
        map_constants_and_settings(e);
        let skill = 0x20;
        e.mem.set_i32(0x0119_b144 + 4 * skill, 5);
        e.mem.set_u32(0x0119_b17c + 4 * skill, 0x011c_d014);
        e.mem.set_u32(0x011c_2408, 0x173f);
        e.mem.set_u32(0x011c_278c, 0x1b3f);
        e.mem.set_f32(0x011c_db30 + 4, 2.25);
        e.mem.set_f32(0x011c_dd84 + 4, 0.75);
        let v = f64::from(f32::from_bits(case.word(0)));
        let owner = setup_av_owner(e, v);
        // The owner has no actor, so there is no class skill bonus.
        let vtable = e.mem.u32(owner);
        e.mem.set_u32(vtable + 0x24, 0x0500_0124);
        e.register_double(0x0500_0124, |_, _| 0u32.into_ret());
        vec![owner, skill]
    })
    .run()
    .assert_same();

    // 00643bf0
    Diff::new(entry!(
        0x0064_3bf0,
        unplaced_a_009::read_setting_table_row(i32, Ptr, Ptr)
    ))
    .family(&FORMS)
    .family(&GAME_UPDATE)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        map_constants_and_settings(e);
        let entries: &[(u32, u32)] = &[
            (0x1111_2222, 3.625f32.to_bits()),
            (0x3333_4444, (-1.125f32).to_bits()),
            (0x5555_6666, 0x7f80_0001), // sNaN
        ];
        for (i, &(word_val, fbits)) in entries.iter().enumerate() {
            let setting = alloc_sentinel(e, 8);
            e.mem.set_u32(setting + 4, fbits);
            e.mem.set_u32(0x0119_b144 + 4 * i as u32, word_val);
            e.mem.set_u32(0x0119_b17c + 4 * i as u32, setting);
        }
        let out_w = alloc_sentinel(e, 4);
        let out_v = alloc_sentinel(e, 4);
        vec![case.word(0), out_w, out_v]
    })
    .run()
    .assert_same();
}

#[test]
fn calculate_weapon_dps_covers_weapon_unarmed_mods_npc_and_jip_seam() {
    Diff::new(entry!(
        0x0064_5380,
        unplaced_a_009::calculate_weapon_dps(
            u32, u32, f32, u8, u32, u8, u8, i32, f32, f32, u8, u8, u32
        ) -> f32
    ))
    .family_with_doubles(&FORMS)
    .family(&GAME_UPDATE)
    .family(&MULTIBOUND)
    .family(&CRT)
    .family_with_doubles(&AI)
    .family_with_doubles(&CELL_REFS)
    .family_with_doubles(&PATHING)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[
        // Scenario covers:
        // 0: health <= 0 early exit
        // 1: ranged weapon (type 3), item with mods, explicit ammo, skill_override=-1, perks=1, NPC refraction
        // 2: thrown weapon (type 10), projectile dmg override, skill_override=75, JIP O18 seam triggers
        // 3: melee weapon (type 1), no item, NPC owner, crit_chance>0, flag_a/b=1
        // 4: unarmed player character
        // 5: unarmed NPC with owner
        // 6: NaN health, type 13, zero shots
        // 7, 8: over the clip threshold, with and without the override
        // 9: thrown type 11, projectile without data, no ammo, zero shots
        // 10: unarmed NPC with a zero rate
        // 11, 12, 13: type 0, type 2 and the signed sentinel
        // 14: weapon with unknown type outside the jump table
        // 15: the projectile disappears before the thrown override
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]),
    ])
    .setup(|e, case| {
        map_constants_and_settings(e);
        let mode = case.word(0);
        let actor = alloc_sentinel(e, 0x100);
        let owner = actor + 0xa4;
        let vt_actor = e.mem.alloc(0x460);
        let vt_owner = e.mem.alloc(0x40);
        e.mem.set_u32(vt_actor + 0x21c, 0x00ff_621c);
        e.mem.set_u32(vt_actor + 0x444, 0x00ff_6444);
        e.mem.set_u32(vt_owner + 0xc, 0x00ff_600c);
        e.mem.set_u32(actor, vt_actor);
        e.mem.set_u32(owner, vt_owner);

        if mode == 10 {
            e.mem.set_f32(0x011c_fbf0 + 4, 0.0);
        }
        let is_player = u32::from(matches!(mode, 4 | 7));
        e.mem.set_u32(
            0x011d_ea3c,
            if is_player != 0 { actor } else { 0x9999_0000 },
        );
        e.register_double(0x00ff_621c, move |_, _| is_player.into_ret());
        e.register(0x00ff_6444, |_, _| 23u32.into_ret());
        e.register(0x00ff_600c, |_, a| {
            let v = if a[1] == 0xe { 14.25f64 } else { 19.75f64 };
            v.into_ret()
        });

        let weapon = alloc_sentinel(e, 0x200);
        let vt_part = e.mem.alloc(0x20);
        e.mem.set_u32(vt_part + 0x10, 0x00ff_6010);
        e.mem.set_u32(weapon + 0x9c, vt_part);
        e.mem.set_f32(
            weapon + 0x14c,
            if matches!(mode, 6 | 9) { 0.0 } else { 3.25 },
        );
        e.mem.set_f32(weapon + 0x150, 0.425);
        e.mem.set_f32(weapon + 0x154, 1.625);
        e.mem.set_f32(weapon + 0x178, 0.875);
        e.mem
            .set_u32(weapon + 0x12c, if mode == 11 { 0 } else { 0x200 });
        e.mem
            .set_u16(weapon + 0x1c0, if mode == 11 { 0 } else { 35 });
        e.register(0x00ff_6010, |e, _| {
            e.mem.set_f32(0x011c_e2c0 + 4, 1.375);
            42u32.into_ret()
        });

        let item = alloc_sentinel(e, 0x20);
        let ammo = alloc_sentinel(e, 0x100);
        let proj = alloc_sentinel(e, 0x100);
        let proj_data = alloc_sentinel(e, 0x40);
        e.mem
            .set_u32(proj + 0x84, if mode == 9 { 0 } else { proj_data });

        // Doubles for complex callees
        e.register(0x004b_d510, |_, a| {
            f64::from(f32::from_bits(a[0]).floor()).into_ret()
        });
        e.register(0x004b_d8d0, |e, a| {
            e.mem.set_f32(a[2], 7.375);
            1u32.into_ret()
        });
        e.register(0x004b_da70, |_, a| {
            u32::from(a[1] == 2 || a[1] == 0xc).into_ret()
        });
        e.register(0x0064_5dc0, |_, _| 2.75f64.into_ret());
        e.register_double(0x0052_5980, move |_, _| {
            if mode == 9 { 0u32 } else { ammo }.into_ret()
        });
        e.register(0x0059_a030, |_, a| {
            f64::from(f32::from_bits(a[2]) * 1.125).into_ret()
        });
        let mut projectile_reads = 0;
        e.register_double(0x0052_5a90, move |_, _| {
            projectile_reads += 1;
            if matches!(mode, 1 | 2 | 9) || (mode == 15 && projectile_reads <= 3) {
                proj
            } else {
                0
            }
            .into_ret()
        });
        e.register(0x006a_78f0, |_, _| 11.625f64.into_ret());
        e.register(0x0052_5b20, |_, _| 2u32.into_ret());
        let wtype: i32 = match mode {
            1 => 3,
            2 => 10,
            3 => 1,
            6 => 13,
            9 | 15 => 11,
            11 => 0,
            12 => 2,
            13 => -1,
            14 => 14,
            _ => 3,
        };
        e.register_double(0x0044_6390, move |_, _| (wtype as u32).into_ret());
        e.register_double(0x004f_e160, move |_, _| {
            if matches!(mode, 7 | 8) { 9u32 } else { 5 }.into_ret()
        });
        e.register(0x008d_85e0, |_, _| 0x20u32.into_ret());
        e.register(0x0066_ef50, |_, _| 67.5f64.into_ret());
        e.register(0x005e_58f0, |e, a| {
            let cur = e.mem.f32(a[4]);
            e.mem.set_f32(a[4], cur + 4.125);
            Ret::default()
        });
        e.register(0x0064_77b0, |_, _| 1.125f64.into_ret());
        e.register_double(0x004c_0c30, move |_, _| u32::from(mode != 12).into_ret());
        e.register_double(0x0052_4b40, move |_, _| {
            u32::from(matches!(mode, 2 | 9)).into_ret()
        });
        e.register(0x0064_5c40, |_, _| 0.625f64.into_ret());
        e.register(0x008d_1eb0, |_, _| 1.75f64.into_ret());
        e.register(0x0064_6d00, |_, a| {
            f64::from(0.5 + 0.5 * f32::from_bits(a[0])).into_ret()
        });

        if mode == 2 {
            e.set_jip_patches(jip_patches::NPC_PERKS);
            e.on_site(SiteSlot::new(Owner::Jip, 0x0064_570f), |_, _| Some(1));
        }

        let health_bits = match mode {
            0 => (-0.125f32).to_bits(),
            6 => 0x7fc0_0001,
            _ => 0.725f32.to_bits(),
        };
        let passed_owner = owner;
        let passed_weapon = if matches!(mode, 4 | 5 | 10) {
            0
        } else {
            weapon
        };
        let use_perks = u32::from(mode == 1);
        let passed_item = if mode == 1 { item } else { 0 };
        let ignore_clip = u32::from(matches!(mode, 1 | 8));
        let no_jam = u32::from(mode == 3);
        let skill_override: i32 = if mode == 2 { 75 } else { -1 };
        let crit_chance = if mode == 3 { 0.175f32 } else { 0.0 };
        let crit_mult = if matches!(mode, 1 | 3 | 11) {
            1.375f32
        } else {
            0.0
        };
        let flag_a = u32::from(mode == 1 || mode == 3);
        let flag_b = u32::from(mode == 2 || mode == 3);
        let passed_ammo = if mode == 1 { ammo } else { passed_weapon };

        vec![
            passed_owner,
            passed_weapon,
            health_bits,
            use_perks,
            passed_item,
            ignore_clip,
            no_jam,
            skill_override as u32,
            crit_chance.to_bits(),
            crit_mult.to_bits(),
            flag_a,
            flag_b,
            passed_ammo,
        ]
    })
    .allow_nan_payloads()
    .run()
    .assert_same();
}

#[test]
fn weapon_getters_read_distinct_offsets_and_quiet_snan() {
    // 00645c20 (u16 at +0x1c0)
    Diff::new(entry!(
        0x0064_5c20,
        unplaced_a_009::weapon_critical_damage(Ptr) -> u16
    ))
    .family(&FORMS)
    .inputs(&[Input::Of(&[0, 1, 0x1234, 0xffff])])
    .setup(|e, case| {
        let this = alloc_sentinel(e, 0x1d0);
        e.mem.set_u16(this + 0x1c0, case.word(0) as u16);
        vec![this]
    })
    .run()
    .assert_same();

    // 00645c80 (bit 0x200 at +0x12c)
    Diff::new(entry!(
        0x0064_5c80,
        unplaced_a_009::weapon_has_flag_0x200(Ptr) -> bool
    ))
    .family(&FORMS)
    .inputs(&[Input::Of(&[0, 0x200, 0xffff_fdff, 0xffff_ffff])])
    .setup(|e, case| {
        let this = alloc_sentinel(e, 0x140);
        e.mem.set_u32(this + 0x12c, case.word(0));
        vec![this]
    })
    .run()
    .assert_same();

    // 00645c60 (+0x178), 00645ca0 (+0x14c), 00645cc0 (+0x150), 00645ce0 (+0x154)
    let weapon_setup = |offset: u32| {
        move |e: &mut Engine, case: &Case| {
            let this = alloc_sentinel(e, 0x190);
            e.mem.set_u32(this + offset, case.f32(0).to_bits());
            vec![this]
        }
    };
    Diff::new(entry!(0x0064_5c60, unplaced_a_009::weapon_refraction_a(Ptr) -> f32))
        .family(&FORMS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::F32])
        .setup(weapon_setup(0x178))
        .run()
        .assert_same();
    Diff::new(entry!(0x0064_5ca0, unplaced_a_009::weapon_shots_per_second_base(Ptr) -> f32))
        .family(&FORMS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::F32])
        .setup(weapon_setup(0x14c))
        .run()
        .assert_same();
    Diff::new(entry!(0x0064_5cc0, unplaced_a_009::weapon_attack_time(Ptr) -> f32))
        .family(&FORMS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::F32])
        .setup(weapon_setup(0x150))
        .run()
        .assert_same();
    Diff::new(entry!(0x0064_5ce0, unplaced_a_009::weapon_reload_time(Ptr) -> f32))
        .family(&FORMS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::F32])
        .setup(weapon_setup(0x154))
        .run()
        .assert_same();
}

#[test]
fn medicine_and_survival_effectiveness_and_limb_condition_string() {
    // 00649530 & 00649580
    let effectiveness_setup = |e: &mut Engine, case: &Case| {
        map_constants_and_settings(e);
        let val = f64::from(f32::from_bits(case.word(0)));
        let owner = setup_av_owner(e, val);
        vec![owner]
    };
    let effectiveness_inputs = &[Input::Of(
        &const {
            [
                0.0f32.to_bits(),
                37.375f32.to_bits(),
                83.625f32.to_bits(),
                100.0f32.to_bits(),
            ]
        },
    )];
    Diff::new(entry!(0x0064_9530, unplaced_a_009::calculate_medicine_effectiveness(Ptr) -> f32))
        .actor_values()
        .inputs(effectiveness_inputs)
        .setup(effectiveness_setup)
        .run()
        .assert_same();
    Diff::new(entry!(0x0064_9580, unplaced_a_009::calculate_survival_effectiveness(Ptr) -> f32))
        .actor_values()
        .inputs(effectiveness_inputs)
        .setup(effectiveness_setup)
        .run()
        .assert_same();

    // 006495d0
    Diff::new(entry!(
        0x0064_95d0,
        unplaced_a_009::format_limb_condition_string(i32, u32, u32, u32)
    ))
    .family(&FORMS)
    .family(&GAME_UPDATE)
    .inputs(&[
        Input::Of(&[0x18, 0x19, 0x1e, 0x1f, 0x20]),
        Input::Flag, // name present or null
        Input::Flag, // buffer present or null
    ])
    .setup(|e, case| {
        map_constants_and_settings(e);
        let stage = e.mem.alloc(0x10);
        e.mem.set_cstr(stage, b"Crippled");
        let broken = e.mem.alloc(0x10);
        e.mem.set_cstr(broken, b"Broken");
        e.mem.set_u32(0x011d_30b4 + 4, stage);
        e.mem.set_u32(0x011d_41a4 + 4, broken);
        let name = if case.word(1) != 0 {
            let n = e.mem.alloc(0x10);
            e.mem.set_cstr(n, b"Head");
            n
        } else {
            0
        };
        let buffer = if case.word(2) != 0 {
            alloc_sentinel(e, 0x40)
        } else {
            0
        };
        e.register(0x0040_6d00, |e, a| {
            e.mem.set_u32(a[0], a[2]);
            Ret::default()
        });
        vec![case.word(0), name, buffer, 0x40]
    })
    .run()
    .assert_same();
}
