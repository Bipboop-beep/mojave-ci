//! Differential checks for melee combat decisions.
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::ai::melee;

#[test]
fn allows_power_attack() {
    Diff::new(entry!(0x009c_f420,melee::allows_power_attack(Ptr,u32)->bool))
        .family(&engine_typed::ai::AI)
        .family(&engine_typed::forms::FORMS)
        .family_with_doubles(&engine_typed::interface::INTERFACE)
        .family(&engine_typed::cell_refs::CELL_REFS)
        .family(&engine_typed::pathing::PATHING)
        .inputs(&[
            Input::Of(&[0x5b, 0x5c, 0x5d, 0x5e, 0x5f, 0x60, 0x61, u32::MAX]),
            Input::Of(&[0, 1, 128]),
            Input::Flag,
            Input::Of(&[0, 1, 255]),
        ])
        .setup(|e, c| {
            e.map(0x0101_2000, 0x1000);
            let procedure = e.mem.alloc(0x90);
            let owner = e.mem.alloc(0x100);
            let style = e.mem.alloc(0xb0);
            e.mem.set_u32(procedure + 4, owner);
            e.mem.set_u32(owner + 0xf4, style);
            e.mem.set_u8(style + 0x8c, c.word(1) as u8);
            e.mem.set_u32(style + 0xa8, c.word(2));
            if (0x5c..=0x60).contains(&c.word(0)) {
                e.mem
                    .set_u8(style + 0x98 + (c.word(0) - 0x5c), c.word(3) as u8);
            }
            vec![procedure, c.word(0)]
        })
        .run()
        .assert_same();
}

fn block_world(e: &mut Engine, mode: u32, blocking: bool) -> Vec<u32> {
    e.map(0x0101_2000, 0x1000);
    e.map(0x011c_4000, 0x1000);
    e.mem.set_u32(0x011c_4b4c, 1);
    let p = e.mem.alloc(0x100);
    let owner = e.mem.alloc(0x100);
    let actor = e.mem.alloc(0x200);
    let enemy = e.mem.alloc(0x200);
    let process = e.mem.alloc(0x100);
    let other = e.mem.alloc(0x100);
    let table = e.mem.alloc(0x500);
    let state = e.mem.alloc(4);
    let animation = e.mem.alloc(0x200);
    let sequence = e.mem.alloc(0x60);
    let item = e.mem.alloc(0x20);
    e.mem.set_u32(p + 4, owner);
    e.mem.set_u32(p + 0x14, u32::from(mode != 0));
    e.mem.set_u32(p + 0x58, 2f32.to_bits());
    e.mem
        .set_u32(p + 0x5c, if mode == 4 { 3f32 } else { 1f32 }.to_bits());
    e.mem.set_u32(owner + 0xbc, actor);
    if mode != 1 {
        e.mem.set_u32(owner + 0xc0, enemy);
    }
    e.mem.set_u32(owner + 0x9c, state);
    e.mem.set_u8(state, u8::from(mode != 0));
    e.mem.set_u32(actor + 0x68, process);
    e.mem.set_u32(enemy + 0x68, other);
    e.mem.set_u32(animation + 0xe8, sequence);
    for object in [actor, enemy, process, other] {
        e.mem.set_u32(object, table);
    }
    for slot in [0x148, 0x1e4, 0x230, 0x234, 0x3e4, 0x428] {
        e.mem.set_u32(table + slot, 0x1000 + slot);
    }
    e.register_double(0x1148, move |_, _| {
        if mode == 3 { 0 } else { item }.into_ret()
    });
    e.register_double(0x11e4, move |_, _| {
        if mode == 2 { animation } else { 0 }.into_ret()
    });
    e.register_double(0x1230, |_, _| false.into_ret());
    e.register_double(0x1234, move |_, _| (mode == 5).into_ret());
    e.register_double(0x13e4, move |_, a| {
        let action: u32 = if a[0] == process {
            if blocking {
                7
            } else {
                0
            }
        } else if mode == 6 {
            4
        } else {
            0
        };
        action.into_ret()
    });
    e.register_double(0x1428, move |_, a| {
        if a[0] == enemy && mode == 7 { owner } else { 0 }.into_ret()
    });
    e.register_double(0x00aa_5230, move |_, _| {
        if mode == 8 { 4u32 } else { 5u32 }.into_ret()
    });
    e.mem.set_u8(item + 4, 0x29); // Ammo has no health component.
    e.mem
        .set_u32(0x0101_2054, if mode == 9 { 0f32 } else { 1f32 }.to_bits());
    vec![p]
}

#[test]
fn update_block() {
    Diff::new(entry!(0x009c_cfb0, melee::update_block(Ptr)))
        .family(&engine_core::typed::leaf::LEAVES)
        .family(&engine_typed::ai::AI)
        .family(&engine_typed::scene::SCENE)
        .family(&engine_typed::animation::ANIMATION)
        .family(&engine_typed::magic::MAGIC)
        .family(&engine_typed::forms::FORMS)
        .family(&engine_typed::dispatch::DISPATCH)
        .family(&engine_typed::cell_refs::CELL_REFS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9]), Input::Flag])
        .setup(|e, c| block_world(e, c.word(0), c.word(1) != 0))
        .goes_by_address(&[0x00aa_5230])
        .run()
        .assert_same();
}

#[test]
fn reconsider_block() {
    Diff::new(entry!(0x009c_d150, melee::reconsider_block(Ptr)))
        .family(&engine_core::typed::leaf::LEAVES)
        .family(&engine_typed::ai::AI)
        .family(&engine_typed::scene::SCENE)
        .family(&engine_typed::animation::ANIMATION)
        .family(&engine_typed::magic::MAGIC)
        .family(&engine_typed::forms::FORMS)
        .family(&engine_typed::dispatch::DISPATCH)
        .family(&engine_typed::cell_refs::CELL_REFS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9]), Input::Flag])
        .setup(|e, c| block_world(e, c.word(0), c.word(1) != 0))
        .goes_by_address(&[0x00aa_5230])
        .run()
        .assert_same();
}

#[test]
fn display_melee_state() {
    Diff::new(entry!(
        0x009c_f700,
        melee::display_melee_state(Ptr, u32, u32, u32)
    ))
    .family(&engine_typed::ai::AI)
    .family(&engine_typed::pathing::PATHING)
    .family(&engine_typed::cell_refs::CELL_REFS)
    .family(&engine_typed::forms::FORMS)
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2, 4, 8, 15]),
        Input::Of(&[0x1a, 0x20, 0x5c, 0x5d, 0x5e, 0x5f, 0x60, 0xff]),
    ])
    .setup(|e, c| {
        for page in [
            0x0101_1000,
            0x0101_2000,
            0x0109_0000,
            0x011a_5000,
            0x011f_1000,
        ] {
            e.map(page, 0x1000);
        }
        let p = e.mem.alloc(0x90);
        let owner = e.mem.alloc(0x100);
        let actor = e.mem.alloc(0x200);
        let mover = e.mem.alloc(0x100);
        let text = e.mem.alloc(32);
        let vt = e.mem.alloc(0x30);
        let flags = c.word(1);
        e.mem.set_u32(p + 4, owner);
        e.mem.set_u32(owner + 0xbc, actor);
        e.mem.set_u32(actor + 0x190, mover);
        e.mem.set_u32(mover, vt);
        e.mem.set_u32(text, vt);
        e.mem.set_u32(vt + 0x20, 0x1020);
        e.mem.set_u32(vt + 0x14, 0x1014);
        e.mem.set_u8(mover + 0x71, u8::from(flags != 15));
        e.mem.set_u32(mover + 0x6c, 4);
        e.mem.set_u32(p + 0x10, c.word(0));
        e.mem.set_u32(p + 0x1c, c.word(2));
        e.mem.set_u8(p + 0x64, u8::from(flags == 4));
        e.mem.set_u16(p + 0x6c, flags as u16);
        e.mem.set_f32(0x011f_1bf0, 12.5);
        for off in [0x20, 0x28, 0x48] {
            e.mem.set_f32(p + off, 3.0);
            e.mem.set_f32(p + off + 4, flags as f32);
        }
        for (i, label) in [
            0x0109_0cb8,
            0x0109_0cb0,
            0x0109_0e20,
            0x0109_0e10,
            0x0109_0e04,
            0x0109_0df8,
            0x0109_0dec,
        ]
        .into_iter()
        .enumerate()
        {
            e.mem.set_u8(label, b'A' + i as u8);
        }
        e.register_double(0x1020, move |_, _| flags.into_ret());
        e.register_double(0x0040_6d00, |e, a| {
            e.mem.set_u8(a[0], b'T');
            1u32.into_ret()
        });
        e.register_double(0x1014, move |e, a| {
            if a[3] == 0x0109_0e30 {
                e.mem.set_u32(p + 0x14, flags % 3);
            }
            if matches!(a[3], 0x0109_0e30 | 0x0109_0db8) {
                let initial = e.mem.u8(a[5]);
                e.mem.set_u8(text + 4 + (a[3] & 15), initial);
            }
            ().into_ret()
        });
        vec![p, text, 5, 6]
    })
    .goes_by_address(&[0x00ec_61c0, 0x0040_6d30])
    .run()
    .assert_same();
}

#[test]
fn path_to_melee_point() {
    Diff::new(entry!(0x009c_e5b0, melee::path_to_melee_point(Ptr, u32)))
        .family(&engine_core::typed::leaf::LEAVES)
        .family(&engine_typed::pathing::PATHING)
        .family(&engine_typed::cell_refs::CELL_REFS)
        .family(&engine_typed::ai_queries::AI_QUERIES)
        .family(&engine_typed::magic::MAGIC)
        .family(&engine_typed::scripts::SCRIPTS)
        .family(&engine_typed::forms::FORMS)
        .family(&engine_typed::game_update::GAME_UPDATE)
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag])
        .setup(|e, c| {
            for page in [
                0x0101_2000,
                0x0101_6000,
                0x0101_7000,
                0x0101_8000,
                0x0101_e000,
                0x0104_e000,
                0x0106_b000,
                0x0108_e000,
                0x0119_e000,
                0x011c_f000,
                0x011f_4000,
            ] {
                e.map(page, 0x1000);
            }
            e.mem.set_f32(0x0101_712c, 5.0);
            e.mem.set_f32(0x0101_7b78, 10.0);
            e.mem.set_f32(0x011c_f124, 20.0);
            e.mem.set_f32(0x011c_f4e4, 3.0);
            let p = e.mem.alloc(0x90);
            let owner = e.mem.alloc(0x100);
            let state = e.mem.alloc(0x100);
            let actor = e.mem.alloc(0x200);
            let enemy = e.mem.alloc(0x200);
            let cell = e.mem.alloc(0x100);
            let point = e.mem.alloc(12);
            let vt = e.mem.alloc(0x200);
            let mode = c.word(0);
            e.map(0x0106_d000, 0x1000);
            e.mem.set_u32(0x0106_d1dc, 0x1020);
            e.register_double(0x1020, |_, _| ().into_ret());
            for (addr, delta) in [(0x00fd_f1c0, 1), (0x00fd_f1c4, u32::MAX)] {
                e.register_double(addr, move |e, a| {
                    let count = e.mem.u32(a[0]).wrapping_add(delta);
                    e.mem.set_u32(a[0], count);
                    count.into_ret()
                });
            }
            e.mem.set_u32(p + 4, owner);
            e.mem.set_u32(owner + 0xbc, actor);
            e.mem.set_u32(owner + 0xc0, enemy);
            e.mem.set_u32(owner + 0x9c, state);
            e.mem.set_u8(state + 0x70, c.word(1) as u8);
            e.mem.set_f32(p + 0x58, 16.0);
            e.mem.set_u32(enemy, vt);
            e.mem.set_u32(enemy + 0x40, cell);
            e.mem.set_u32(vt + 0x1f4, 0x1010);
            e.mem.set_f32(point, 123.0);
            e.register_double(0x1010, move |_, _| (enemy + 0x30).into_ret());
            e.register_double(0x006d_ce10, move |e, a| {
                e.mem.set_u32(a[0] + 0x18, cell);
                e.mem.set_f32(a[0] + 4, 123.0);
                a[0].into_ret()
            });
            e.register_double(0x006d_ed70, move |_, _| (mode != 0).into_ret());
            e.register_double(0x009a_7940, move |_, _| (mode == 2).into_ret());
            e.register_double(0x008b_e1b0, |_, _| 4.0f32.into_ret());
            e.register_double(0x009a_6830, |_, _| 18.0f32.into_ret());
            e.register_double(0x00aa_13e0, |e, a| e.mem.alloc(a[0]).into_ret());
            e.register_double(0x0090_5450, |e, a| {
                e.mem.set_u32(a[0] + 8, 1);
                0u32.into_ret()
            });
            // Observe the request parameters and the submitted goal independently of the mover.
            e.register_double(0x008b_3880, |e, a| {
                e.mem.set_u32(a[1] + 0x74, a[5]);
                ().into_ret()
            });
            e.register_double(0x008b_3630, |e, a| {
                let radius = e.mem.u32(a[1] + 0x74);
                e.mem.set_u32(a[0] + 0x100, radius);
                true.into_ret()
            });
            vec![p, point]
        })
        .goes_by_address(&[
            0x0099_6de0,
            0x0099_6e00,
            0x008b_e1b0,
            0x0097_f2f0,
            0x009c_e560,
            0x009a_6830,
            0x008b_3880,
            0x008b_3630,
            0x009a_7940,
            0x00aa_13e0,
            0x0090_5450,
        ])
        .run()
        .assert_same();
}

#[test]
fn update_dodge() {
    Diff::new(entry!(0x009c_db00, melee::update_dodge(Ptr)))
        .family(&engine_typed::ai::AI)
        .family(&engine_typed::pathing::PATHING)
        .family(&engine_typed::magic::MAGIC)
        .family(&engine_typed::facegen::FACEGEN)
        .family(&engine_typed::scene::SCENE)
        .family(&engine_typed::forms::FORMS)
        .family(&engine_typed::scripts::SCRIPTS)
        .family(&engine_typed::cell_refs::CELL_REFS)
        .family(&engine_typed::game_update::GAME_UPDATE)
        .family(&engine_typed::dispatch::DISPATCH)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6]),
            Input::Of(&[0, 1, 2, 5, 0x108, 0x202]),
        ])
        .setup(|e, c| {
            let case = c.word(0);
            let mode = c.word(1);
            let p = block_world(e, 1, false)[0];
            for page in [0x011d_e000, 0x011f_1000, 0x011c_e000] {
                e.map(page, 0x1000);
            }
            let owner = e.mem.u32(p + 4);
            let actor = e.mem.u32(owner + 0xbc);
            let mover = e.mem.alloc(0x200);
            let table = e.mem.alloc(0x40);
            e.mem.set_u32(actor + 0x190, mover);
            e.mem.set_u32(mover, table);
            e.mem.set_u32(mover + 0x6c, 6);
            e.mem.set_u8(mover + 0x71, 1);
            e.mem.set_u32(table + 0x20, 0x2020);
            e.mem.set_u32(table + 0x10, 0x2010);
            e.mem.set_u32(table + 0xc, 0x200c);
            e.register_double(0x2020, move |_, _| mode.into_ret());
            e.register_double(0x2010, |_, _| 0u32.into_ret());
            e.register_double(0x200c, |e, a| {
                e.mem.set_u32(a[0] + 0x100, a[1]);
                0u32.into_ret()
            });
            e.mem.set_u8(0x011f_1768, 1);
            e.mem.set_u32(p + 0x10, if case == 0 { 1 } else { 2 });
            e.mem.set_f32(0x011f_1bf0, 10.0);
            e.mem.set_f32(p + 0x2c, if case == 1 { 9.0 } else { 10.0 });
            e.mem.set_f32(p + 0x34, if case == 4 { 0.0 } else { 11.0 });
            e.mem.set_u8(0x011d_ea2a, 1);
            e.mem
                .set_f32(0x011c_eb9c, if case == 4 { 1.0 } else { 1.5 });
            if case == 3 {
                e.mem.set_u16(p + 0x6c, 0xf);
            }
            if case >= 5 {
                let enemy = e.mem.alloc(0x200);
                let process = e.mem.alloc(0x40);
                let vt = e.mem.alloc(0x400);
                e.mem.set_u32(owner + 0xc0, enemy);
                e.mem.set_u32(enemy + 0x68, process);
                e.mem.set_u32(process, vt);
                e.mem.set_u32(vt + 0x3e4, 0x2030);
                e.register_double(0x2030, |_, _| 2u32.into_ret());
                e.mem
                    .set_f32(0x011c_e384, if case == 5 { 4.0 } else { 5.0 });
            }
            vec![p]
        })
        .goes_by_address(&[0x00aa_5230])
        .run()
        .assert_same();
}

#[test]
fn choose_maneuver() {
    Diff::new(entry!(0x009c_d5e0, melee::choose_maneuver(Ptr)))
        .family(&engine_typed::magic::MAGIC)
        .family(&engine_typed::facegen::FACEGEN)
        .family(&engine_typed::scene::SCENE)
        .family(&engine_typed::animation::ANIMATION)
        .family(&engine_typed::sky::SKY)
        .family(&engine_typed::ai_queries::AI_QUERIES)
        .family(&engine_typed::scripts::SCRIPTS)
        .family(&engine_typed::cell_refs::CELL_REFS)
        .family(&engine_typed::game_update::GAME_UPDATE)
        .family(&engine_typed::dispatch::DISPATCH)
        .family(&engine_typed::draw_f::DRAW_F)
        .family(&engine_typed::pathing::PATHING)
        .family(&engine_typed::crt::CRT)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8]),
            Input::Of(&[0, 1, 2, 4, 8]),
            Input::Flag,
        ])
        .setup(|e, c| {
            let case = c.word(0);
            let direction = c.word(1);
            let idle = c.word(2) != 0;
            let p = block_world(e, if case == 0 { 1 } else { 2 }, false)[0];
            for page in [
                0x0101_7000,
                0x0102_0000,
                0x0104_f000,
                0x011d_e000,
                0x011f_1000,
                0x011c_e000,
                0x0127_0000,
            ] {
                e.map(page, 0x1000);
            }
            let owner = e.mem.u32(p + 4);
            let actor = e.mem.u32(owner + 0xbc);
            let enemy = e.mem.u32(owner + 0xc0);
            let mover = e.mem.alloc(0x200);
            let table = e.mem.alloc(0x40);
            let style = e.mem.alloc(0x100);
            e.mem.set_u32(owner + 0xf4, style);
            e.mem.set_u32(actor + 0x190, mover);
            e.mem.set_u32(mover, table);
            e.mem.set_u32(mover + 0x6c, 6);
            e.mem.set_u8(mover + 0x71, 1);
            e.mem.set_u32(table + 0x10, 0x2010);
            e.mem.set_u32(table + 0xc, 0x200c);
            e.register_double(0x2010, |_, _| 0u32.into_ret());
            e.register_double(0x200c, |e, a| {
                e.mem.set_u32(a[0] + 0x100, a[1]);
                0u32.into_ret()
            });
            e.mem.set_f64(0x0104_f2f0, 25.0);
            e.mem.set_f64(0x0102_0758, 10.0);
            e.mem.set_f64(0x0101_7a40, 100.0);
            e.mem.set_f32(0x011c_e384, -1.0);
            e.mem.set_u8(0x011d_ea2a, 1);
            e.mem.set_f32(0x011f_1bf0, 10.0);
            if case != 7 {
                e.mem.set_u32(0x011d_ea3c, enemy);
            }
            e.mem.set_u32(p + 0x10, u32::from(case == 3));
            e.mem.set_u32(p + 0x14, if case == 5 { 2 } else { 0 });
            e.mem.set_u8(p + 0x50, u8::from(case == 4));
            e.mem.set_u8(actor + 0x14d, u8::from(case == 6));
            for off in (0x5c..=0x78).step_by(4) {
                e.mem.set_f32(style + off, off as f32 / 64.0);
            }
            e.register_double(0x008a_7570, move |_, a| {
                if a[0] == enemy && idle { 2u32 } else { 0 }.into_ret()
            });
            e.register_double(0x009a_96c0, |_, _| true.into_ret());
            e.register_double(0x0089_3530, |_, _| 0.625f32.into_ret());
            e.register_double(0x0088_4dc0, |_, _| 35.75f64.into_ret());
            e.register_double(0x0064_4990, move |_, _| {
                match case {
                    2..=5 => -1f32,
                    _ => 5f32,
                }
                .into_ret()
            });
            e.register_double(0x0064_4a70, move |_, _| direction.into_ret());
            e.register_double(0x0064_65f0, |_, a| f32::from_bits(a[0]).into_ret());
            e.register_double(0x0089_7910, move |_, a| {
                if case == 8 { 0 } else { a[1] }.into_ret()
            });
            e.register_double(0x0089_7b50, |_, _| 1.5f32.into_ret());
            vec![p]
        })
        .goes_by_address(&[
            0x0099_6de0,
            0x0099_6e00,
            0x008a_7570,
            0x009a_96c0,
            0x0089_3530,
            0x0088_4dc0,
            0x0098_0070,
            0x0064_4990,
            0x0048_7f50,
            0x009c_fd20,
            0x009c_e560,
            0x004a_8ae0,
            0x009c_dae0,
            0x0064_65f0,
            0x0089_7910,
            0x0089_7b50,
            0x008b_3a20,
            0x008d_7f40,
            0x009c_f660,
            0x0051_b860,
            0x009a_7c40,
            0x009c_fbd0,
            0x009c_dac0,
            0x009b_0bd0,
            0x009c_fc60,
        ])
        .goes_by_address(&[0x00aa_5230])
        .run()
        .assert_same();
}

#[test]
fn choose_spacing() {
    Diff::new(entry!(0x009c_d430, melee::choose_spacing(Ptr)))
        .family(&engine_typed::facegen::FACEGEN)
        .family(&engine_typed::scene::SCENE)
        .family(&engine_typed::game_update::GAME_UPDATE)
        .family(&engine_typed::magic::MAGIC)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9]), Input::Flag])
        .setup(|e, c| {
            let case = c.word(0);
            let p = block_world(e, 1, false)[0];
            let owner = e.mem.u32(p + 4);
            let state = e.mem.alloc(0x80);
            e.mem.set_u32(owner + 0x9c, state);
            e.mem.set_u8(state, u8::from(case == 3));
            e.mem.set_u8(state + 0x70, u8::from(case == 2));
            e.mem.set_u32(p + 0x10, u32::from(case == 0));
            e.mem.set_u32(p + 0x14, u32::from(case == 4));
            e.map(0x011c_e000, 0x1000);
            e.mem
                .set_f32(0x011c_eb9c, if c.word(1) == 0 { 1.0 } else { 0.5 });
            e.register_double(0x009c_fd20, |_, _| 3.0f32.into_ret());
            e.register_double(0x009c_e560, |_, _| 2.0f32.into_ret());
            e.register_double(0x009c_efd0, move |_, _| (case <= 2).into_ret());
            e.register_double(0x009a_6ae0, move |_, _| (case == 1).into_ret());
            e.register_double(0x009c_f030, move |_, _| (case >= 6).into_ret());
            e.register_double(0x009c_fd70, move |_, _| (case == 7).into_ret());
            for destination in [0x009c_d150, 0x009c_e190, 0x009c_df00, 0x009c_d5e0] {
                e.register_double(destination, move |e, a| {
                    e.mem.set_u32(a[0] + 0x10, destination);
                    ().into_ret()
                });
            }
            vec![p]
        })
        .goes_by_address(&[
            0x0099_6de0,
            0x0099_6e00,
            0x009c_fd20,
            0x009c_e560,
            0x009c_efd0,
            0x0097_f2d0,
            0x009a_6ae0,
            0x009c_e190,
            0x0098_1900,
            0x009c_f030,
            0x009c_d5e0,
            0x009c_d150,
            0x009c_fd70,
            0x009c_df00,
        ])
        .run()
        .assert_same();
}

#[test]
fn update_advance() {
    Diff::new(entry!(0x009c_e1d0, melee::update_advance(Ptr)))
        .family(&engine_core::typed::leaf::LEAVES)
        .family(&engine_typed::magic::MAGIC)
        .family(&engine_typed::facegen::FACEGEN)
        .family(&engine_typed::scene::SCENE)
        .family(&engine_typed::game_update::GAME_UPDATE)
        .family(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::interface::INTERFACE)
        .family(&engine_typed::forms::FORMS)
        .family(&engine_typed::dispatch::DISPATCH)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]),
            Input::Flag,
        ])
        .setup(|e, c| {
            let case = c.word(0);
            let retreating = c.word(1) != 0;
            let p = block_world(e, 3, case == 3)[0];
            let owner = e.mem.u32(p + 4);
            let state = e.mem.alloc(0x100);
            let actor = e.mem.u32(owner + 0xbc);
            let enemy = e.mem.u32(owner + 0xc0);
            let vt = e.mem.u32(actor);
            for page in [
                0x0101_7000,
                0x011c_e000,
                0x011c_f000,
                0x011a_8000,
                0x0127_0000,
            ] {
                e.map(page, 0x1000);
            }
            e.mem.set_f64(0x0101_7a40, 100.0);
            e.mem
                .set_f32(0x011c_f280, if case == 9 { 0.01 } else { 0.5 });
            e.mem.set_f32(0x011c_eb9c, 1.0);
            e.mem.set_u32(p + 0x10, if case == 0 { 3 } else { 4 });
            e.mem.set_u32(owner + 0x9c, state);
            e.mem.set_u8(state + 0x70, u8::from(case != 1));
            e.mem.set_u32(vt + 0x218, 0x1218);
            e.mem.set_u32(vt + 0x3f8, 0x13f8);
            e.mem.set_u32(vt + 0x1f4, 0x11f4);
            e.register_double(0x1218, move |_, _| (case != 6).into_ret());
            e.register_double(0x13f8, move |_, _| (case != 7).into_ret());
            e.register_double(0x11f4, move |_, _| (enemy + 0x30).into_ret());
            e.register_double(0x009c_fd70, move |_, _| retreating.into_ret());
            e.register_double(0x009c_f030, move |_, _| (case == 2).into_ret());
            e.register_double(0x009a_68b0, |e, a| {
                e.mem.set_f32(a[0], 13.0);
                a[0].into_ret()
            });
            e.register_double(0x008b_3bf0, move |_, _| (case == 1).into_ret());
            e.register_double(0x008b_3c70, |_, _| true.into_ret());
            e.register_double(0x008b_3bb0, move |_, _| (case <= 2).into_ret());
            e.register_double(0x009c_efd0, move |_, a| {
                (case == 4 || (case >= 6 && f32::from_bits(a[2]) > 2.0)).into_ret()
            });
            e.register_double(0x009a_6ae0, move |_, _| (case != 8).into_ret());
            e.register_double(0x0049_5f50, move |_, _| {
                if case == 10 { 0x6cu8 } else { 0 }.into_ret()
            });
            for destination in [
                0x009c_d410,
                0x009c_e5b0,
                0x009c_df00,
                0x009c_f090,
                0x009c_ce70,
            ] {
                e.register_double(destination, move |e, a| {
                    e.mem.set_u32(a[0] + 0x10, destination);
                    ().into_ret()
                });
            }
            vec![p]
        })
        .goes_by_address(&[
            0x0099_6de0,
            0x0099_6e00,
            0x009c_fd20,
            0x009c_e560,
            0x009c_fd70,
            0x009c_f030,
            0x0097_f2d0,
            0x009a_68b0,
            0x008b_3bf0,
            0x008b_3bb0,
            0x009c_d410,
            0x008b_3c70,
            0x009c_e5b0,
            0x0089_4d60,
            0x0089_4cc0,
            0x009c_efd0,
            0x009c_df00,
            0x009a_6ae0,
            0x0049_5f50,
            0x009c_ce70,
        ])
        .goes_by_address(&[0x009c_f090])
        .goes_by_address(&[0x00aa_5230])
        .run()
        .assert_same();
}

#[test]
fn select_power_attack() {
    Diff::new(entry!(0x009c_e870,melee::select_power_attack(Ptr,f32,f32,u32,u32,u32)->u32))
        .family(&engine_core::typed::leaf::LEAVES)
        .family(&engine_typed::forms::FORMS)
        .family(&engine_typed::pathing::PATHING)
        .family(&engine_typed::game_update::GAME_UPDATE)
        .family(&engine_typed::scripts::SCRIPTS)
        .family(&engine_typed::draw_f::DRAW_F)
        .family(&engine_typed::crt::CRT)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9]),
            Input::Of(&[0, 1, 2, 4, 8]),
            Input::Flag,
        ])
        .control_words(&[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f])
        .setup(|e, c| {
            for page in [
                0x0101_2000,
                0x0102_1000,
                0x0109_0000,
                0x011a_5000,
                0x011c_e000,
                0x011f_1000,
            ] {
                e.map(page, 0x1000);
            }
            let case = c.word(0);
            let moves = c.word(1);
            let extended = c.word(2) != 0;
            let p = e.mem.alloc(0x100);
            let owner = e.mem.alloc(0x150);
            let actor = e.mem.alloc(0x200);
            let rules = e.mem.alloc(0x120);
            let anim = e.mem.alloc(0x130);
            let vt = e.mem.alloc(0x200);
            e.mem.set_u32(p + 4, owner);
            e.mem.set_u32(owner + 0xbc, actor);
            e.mem.set_u32(owner + 0xf4, rules);
            e.mem.set_u8(owner + 0xf9, u8::from(case != 1));
            e.mem.set_u8(owner + 0x124, u8::from(case == 5));
            e.mem.set_u32(actor, vt);
            e.mem.set_u32(actor + 0xa4, vt);
            e.mem.set_u32(vt + 0x1e4, 0x1000);
            e.mem.set_u32(vt + 0xc, 0x1004);
            e.mem
                .set_f32(anim + 0x110, if case == 7 { 0.0 } else { 1.25 });
            e.mem.set_f64(0x0101_2070, 1.0);
            e.mem.set_f64(0x0102_1798, 1.25);
            e.mem.set_f64(0x0109_0d68, 0.5);
            e.mem
                .set_f32(0x011c_eb9c, if case == 3 { 4.0 } else { 0.5 });
            e.mem.set_f32(rules + 0xb0, 1.5);
            e.mem
                .set_u32(rules + 0xa8, u32::from(case == 4 || case == 9));
            for i in 0..5 {
                e.mem.set_u32(0x011a_5ac8 + i * 4, 0x5c + i);
                e.mem
                    .set_f32(owner + 0xfc + i * 4, if case == 8 { 4.0 } else { 0.75 });
                let skip = case == 1 || (case == 2 && i != 4);
                e.mem
                    .set_f32(owner + 0x110 + i * 4, if skip { -1.0 } else { 0.125 });
                e.mem
                    .set_u8(rules + 0x98 + i, if case == 9 { 0 } else { (i + 1) as u8 });
            }
            e.register_double(0x1000, move |_, _| anim.into_ret());
            e.register_double(0x1004, move |_, _| {
                if extended { 1.0f64 } else { 0.0 }.into_ret()
            });
            e.register_double(0x0098_1970, move |_, _| (case == 0).into_ret());
            e.register_double(0x0097_ff60, |e, a| {
                e.mem.set_u8(a[0] + 0xf9, 1);
                ().into_ret()
            });
            e.register_double(0x009c_efd0, |_, _| false.into_ret());
            e.register_double(0x009c_fe90, |_, _| 0.75f64.into_ret());
            e.register_double(0x0088_46e0, move |_, _| moves.into_ret());
            e.register_double(0x0094_4460, move |_, a| (moves % a[1]).into_ret());
            e.register_double(0x0098_00e0, move |_, _| (case != 6).into_ret());
            e.register_double(0x0055_d520, |_, _| 0x1234u32.into_ret());
            e.register_double(0x005b_5e40, |_, _| 0u32.into_ret());
            e.register_double(0x0070_3c00, |_, _| 0u32.into_ret());
            e.mem.set_u8(0x011f_158c, u8::from(case == 6));
            let facing = if case == 8 { 3.0f32 } else { 1.0 };
            vec![p, facing.to_bits(), 2.0f32.to_bits(), 0, 1, 0]
        })
        .goes_by_address(&[
            0x0099_6de0,
            0x0098_0070,
            0x0098_1970,
            0x009c_efb0,
            0x0097_ff60,
            0x008d_8220,
            0x009c_fe90,
            0x009c_ef70,
            0x009c_ef90,
            0x0099_28c0,
            0x0098_00e0,
            0x0073_cb80,
            0x009e_8670,
            0x0094_4460,
            0x009c_efd0,
            0x0088_46e0,
        ])
        .goes_by_address(&[0x0055_d520])
        .run()
        .assert_same();
}

#[test]
fn attempt_power_attack() {
    Diff::new(entry!(
        0x009c_f090,
        melee::attempt_power_attack(Ptr, f32, f32)
    ))
    .family(&engine_core::typed::leaf::LEAVES)
    .family(&engine_typed::scene::SCENE)
    .family(&engine_typed::magic::MAGIC)
    .family_with_doubles(&engine_typed::interface::INTERFACE)
    .family(&engine_typed::game_update::GAME_UPDATE)
    .family(&engine_typed::cell_refs::CELL_REFS)
    .family(&engine_typed::dispatch::DISPATCH)
    .family(&engine_typed::draw_f::DRAW_F)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13]),
        Input::Flag,
    ])
    .setup(|e, c| {
        let case = c.word(0);
        let p = block_world(e, if case == 1 { 1 } else { 3 }, false)[0];
        for page in [0x0101_7000, 0x011c_e000, 0x011f_1000] {
            e.map(page, 0x1000);
        }
        let old = e.mem.u32(p + 4);
        let owner = e.mem.alloc(0x160);
        let actor = e.mem.u32(old + 0xbc);
        let enemy = e.mem.u32(old + 0xc0);
        let vt = e.mem.u32(actor);
        let rules = e.mem.alloc(0x120);
        let state = e.mem.alloc(0x80);
        e.mem.set_u32(p + 4, owner);
        e.mem.set_u32(p + 0x14, if case == 0 { 1 } else { 3 });
        e.mem.set_u32(owner + 0xbc, actor);
        e.mem.set_u32(owner + 0xc0, enemy);
        e.mem.set_u32(owner + 0xf4, rules);
        e.mem.set_u32(owner + 0x9c, state);
        e.mem.set_u8(owner + 0x124, u8::from(case != 3));
        e.mem.set_u8(state + 0x70, u8::from(case != 5));
        e.mem.set_f32(0x011f_1bf0, 10.0);
        e.mem.set_f32(p + 0x60, if case == 2 { 9.5 } else { 9.0 });
        e.mem.set_f64(0x0101_2070, 1.0);
        e.mem.set_f64(0x0101_7a40, 100.0);
        e.mem.set_u8(rules + 0xad, if case == 9 { 5 } else { 6 });
        e.mem.set_u32(vt + 0x3f8, 0x13f8);
        e.mem.set_u32(vt + 0x218, 0x1218);
        e.mem.set_u32(vt + 0x1f4, 0x11f4);
        e.register_double(0x13f8, move |_, _| (case != 4).into_ret());
        e.register_double(0x1218, |_, _| false.into_ret());
        e.register_double(0x11f4, |_, a| (a[0] + 0x30).into_ret());
        e.register_double(0x009a_6ae0, move |_, _| (case != 6).into_ret());
        e.register_double(0x009c_e870, move |_, _| {
            if case == 7 { 0xffu32 } else { 0x5c }.into_ret()
        });
        e.register_double(0x009c_f420, move |_, _| (case != 8).into_ret());
        e.register_double(0x0066_ef20, |_, _| 42u32.into_ret());
        e.register_double(0x0097_fc70, |_, _| 50u32.into_ret());
        e.register_double(0x0064_4680, move |_, _| {
            if case == 10 { 20f32 } else { 70.0 }.into_ret()
        });
        e.register_double(0x0064_4580, move |_, _| {
            if case == 11 { 70f32 } else { 10.0 }.into_ret()
        });
        let visible = c.word(1) != 0;
        e.register_double(0x009a_7940, move |_, _| visible.into_ret());
        e.register_double(0x009c_ce70, |e, a| {
            e.mem.set_u32(a[0] + 0x1c, a[1]);
            ().into_ret()
        });
        e.register_double(0x009c_f660, |e, a| {
            e.mem.set_u32(a[0] + 0x10, a[1]);
            ().into_ret()
        });
        vec![p, 1f32.to_bits(), 2f32.to_bits()]
    })
    .goes_by_address(&[
        0x0099_6de0,
        0x0099_6e00,
        0x008d_8220,
        0x0097_f2d0,
        0x009a_6ae0,
        0x008a_7570,
        0x0089_4900,
        0x0089_4d60,
        0x009c_e870,
        0x009c_f420,
        0x0048_7f50,
        0x0098_0070,
        0x009c_f400,
        0x0066_ef20,
        0x0097_fc70,
        0x0064_4680,
        0x0064_4580,
        0x009a_7940,
        0x009c_ce70,
        0x009c_f660,
    ])
    .goes_by_address(&[0x00aa_5230])
    .run()
    .assert_same();
}

#[test]
fn pick_attack() {
    Diff::new(entry!(0x009c_cb20,melee::pick_attack(Ptr,bool,f32,f32,bool,bool,bool,Ptr,Ptr)->u32))
        .family(&engine_typed::facegen::FACEGEN)
        .family(&engine_typed::magic::MAGIC)
        .family(&engine_typed::game_update::GAME_UPDATE)
        .family_with_doubles(&engine_typed::interface::INTERFACE)
        .family(&engine_typed::dispatch::DISPATCH)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]),
            Input::Of(&[0x32, 0x33, 0x34, 0x35, 0x36, 0x37, 0x38, 0x6c, 0xff]),
            Input::Flag,
        ])
        .setup(|e, c| {
            let case = c.word(0);
            let direction = c.word(1);
            let p = block_world(e, if case == 0 { 1 } else { 2 }, false)[0];
            let owner = e.mem.u32(p + 4);
            let actor = e.mem.u32(owner + 0xbc);
            let vt = e.mem.u32(actor);
            let flags = e.mem.alloc(8);
            e.mem.set_u32(flags, 0xaaaaaaaa);
            e.mem.set_u32(flags + 4, 0xbbbbbbbb);
            for page in [0x0101_7000, 0x011a_8000, 0x011c_e000] {
                e.map(page, 0x1000);
            }
            e.mem.set_f64(0x0101_7a40, 100.0);
            e.mem.set_f32(0x011c_eeac, 0.5);
            e.mem.set_u32(vt + 0x218, 0x1218);
            e.mem.set_u8(actor + 0x14d, u8::from(case == 1));
            if case >= 5 {
                e.mem.set_u32(owner + 0xf0, 0x1234);
            }
            if case == 7 {
                e.mem.set_u32(p + 0x10, 4);
            }
            e.register_double(0x1218, move |_, _| (case == 1).into_ret());
            e.register_double(0x0089_3530, |_, _| 0.8f32.into_ret());
            e.register_double(0x0064_4810, move |_, _| {
                u8::from(case == 2 || case == 3).into_ret()
            });
            e.register_double(0x009c_efd0, move |_, _| (case != 4).into_ret());
            e.register_double(0x0070_f490, move |_, _| {
                if case == 7 { 1u32 } else { 3 }.into_ret()
            });
            e.register_double(0x009c_e870, move |_, _| {
                if case == 2 { 0x60u32 } else { 0xff }.into_ret()
            });
            e.register_double(0x0051_f5f0, move |_, _| {
                if case == 5 { 0xffu32 } else { 0x22 }.into_ret()
            });
            for address in [0x0049_5e40, 0x0049_5f50] {
                e.register_double(address, move |_, _| direction.into_ret());
            }
            vec![
                p,
                c.word(2),
                1f32.to_bits(),
                2f32.to_bits(),
                1,
                0,
                1,
                flags,
                flags + 4,
            ]
        })
        .goes_by_address(&[
            0x0099_6de0,
            0x0099_6e00,
            0x009c_efd0,
            0x0049_5e40,
            0x0049_5f50,
            0x0089_3530,
            0x0098_0070,
            0x009c_e870,
            0x0048_7f50,
        ])
        .goes_by_address(&[0x00aa_5230])
        .goes_by_address(&[0x0051_f5f0, 0x0064_4810])
        .run()
        .assert_same();
}

#[test]
fn decide_combat() {
    Diff::new(entry!(0x009c_c510, melee::decide_combat(Ptr)))
        .family(&engine_core::typed::leaf::LEAVES)
        .family(&engine_typed::scene::SCENE)
        .family(&engine_typed::magic::MAGIC)
        .family_with_doubles(&engine_typed::interface::INTERFACE)
        .family(&engine_typed::game_update::GAME_UPDATE)
        .family(&engine_typed::cell_refs::CELL_REFS)
        .family(&engine_typed::dispatch::DISPATCH)
        .family(&engine_typed::draw_f::DRAW_F)
        .family(&engine_typed::facegen::FACEGEN)
        .family(&engine_typed::ai_queries::AI_QUERIES)
        .family(&engine_typed::crt::CRT)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]),
            Input::Of(&[0, 29, 30, 49, 50, 99]),
        ])
        .setup(|e, c| {
            let case = c.word(0);
            let roll = c.word(1);
            let p = block_world(e, if case == 1 { 1 } else { 2 }, false)[0];
            for page in [
                0x0101_7000,
                0x0102_0000,
                0x011c_e000,
                0x011f_1000,
                0x011d_e000,
                0x0127_0000,
            ] {
                e.map(page, 0x1000);
            }
            let owner = e.mem.u32(p + 4);
            let actor = e.mem.u32(owner + 0xbc);
            let enemy = e.mem.u32(owner + 0xc0);
            let vt = e.mem.u32(actor);
            let rules = e.mem.alloc(0x120);
            let state = e.mem.alloc(0x100);
            e.mem.set_u32(p + 0x14, if case == 0 { 1 } else { 3 });
            e.mem.set_u32(p + 0x18, if case == 8 { 2 } else { 0 });
            e.mem.set_u32(owner + 0xf4, rules);
            e.mem.set_u32(owner + 0x9c, state);
            e.mem.set_u8(state + 0x70, u8::from(case != 4));
            e.mem
                .set_f32(state + 0x9c, if case == 10 { 4.0 } else { 5.0 });
            e.mem.set_f32(0x011f_1bf0, 10.0);
            e.mem.set_f64(0x0102_0998, 5.0);
            e.mem.set_f64(0x0101_7a40, 100.0);
            if case != 11 {
                e.mem.set_u32(0x011d_ea3c, enemy);
            }
            e.mem.set_u32(vt + 0x3f8, 0x13f8);
            e.mem.set_u32(vt + 0x1d0, 0x11d0);
            e.register_double(0x13f8, move |_, _| (case != 5).into_ret());
            e.register_double(0x11d0, move |_, _| u32::from(case != 12).into_ret());
            e.register_double(0x0098_1970, move |_, _| (case == 2).into_ret());
            e.register_double(0x0043_01b0, |_, _| 0x4au16.into_ret());
            e.register_double(0x005f_2540, move |_, _| (case == 6).into_ret());
            e.register_double(0x0070_f490, |_, _| 1u32.into_ret());
            e.register_double(0x009c_efd0, move |_, _| (case != 3).into_ret());
            e.register_double(0x0066_ef20, |_, _| 42u32.into_ret());
            e.register_double(0x0097_fc70, |_, _| 50u32.into_ret());
            e.register_double(0x0064_4680, |_, _| 30f32.into_ret());
            e.register_double(0x0064_4580, |_, _| 20f32.into_ret());
            e.register_double(0x008a_1710, |_, _| 0u32.into_ret());
            e.register_double(0x008a_16d0, move |_, _| (case != 7).into_ret());
            e.register_double(0x0049_4710, |_, _| true.into_ret());
            e.register_double(0x0048_7f50, move |_, _| roll.into_ret());
            e.register_double(0x009c_cb20, move |e, a| {
                e.mem.set_u8(a[7], 1);
                e.mem.set_u8(a[8], 1);
                if case == 9 { 0xffu32 } else { 0x20 }.into_ret()
            });
            e.mem.set_u8(0x011f_1768, 1);
            e.register_double(0x009c_ce70, |e, a| {
                e.mem.set_u32(a[0] + 0x1c, a[1]);
                ().into_ret()
            });
            e.register_double(0x0089_4cc0, |e, a| {
                e.mem.set_u8(a[0] + 0xf0, a[1] as u8);
                true.into_ret()
            });
            e.register_double(0x0064_65f0, |_, _| 2.25f32.into_ret());
            vec![p]
        })
        .goes_by_address(&[
            0x0099_6de0,
            0x0099_6e00,
            0x0098_1970,
            0x009c_fd20,
            0x009c_e560,
            0x008a_7570,
            0x0043_01b0,
            0x005f_2540,
            0x0089_4900,
            0x0089_4d60,
            0x009c_efd0,
            0x0066_ef20,
            0x0097_fc70,
            0x0098_0070,
            0x0064_4680,
            0x0097_fb40,
            0x0064_4580,
            0x008a_1710,
            0x008a_16d0,
            0x0097_f2d0,
            0x0049_4710,
            0x0048_7f50,
            0x009c_f6d0,
            0x0081_2870,
            0x0045_65f0,
            0x0064_65f0,
            0x008d_7f40,
            0x0089_4cc0,
            0x0098_1900,
            0x009c_cb20,
            0x0098_3970,
            0x009c_ce70,
        ])
        .run()
        .assert_same();
}

#[test]
fn update_melee() {
    Diff::new(entry!(0x009c_c240, melee::update_melee(Ptr)))
        .family(&engine_typed::facegen::FACEGEN)
        .family(&engine_typed::magic::MAGIC)
        .family(&engine_typed::game_update::GAME_UPDATE)
        .family(&engine_typed::dispatch::DISPATCH)
        .family(&engine_typed::forms::FORMS)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5]),
            Input::Of(&[0, 1, 2, 3, 4, 5]),
            Input::Flag,
        ])
        .setup(|e, c| {
            let maneuver = c.word(0);
            let case = c.word(1);
            let p = block_world(e, 3, false)[0];
            for page in [0x0101_6000, 0x0108_d000, 0x011c_f000, 0x011f_1000] {
                e.map(page, 0x1000);
            }
            let owner = e.mem.u32(p + 4);
            let state = e.mem.alloc(0x100);
            e.mem.set_u32(owner + 0x9c, state);
            e.mem.set_f32(0x0101_2054, -1.0);
            e.mem.set_f32(0x0101_62c0, 2.0);
            e.mem.set_f64(0x0108_d6e8, 0.5);
            e.mem.set_f32(0x011c_f850, 4.0);
            e.mem.set_f32(0x011f_1bf0, 10.0);
            e.mem.set_f32(p + 0x48, if case == 2 { 9.0 } else { 7.0 });
            e.mem.set_f32(p + 0x4c, if case == 1 { 0.0 } else { 2.0 });
            e.mem.set_u32(p + 0x14, if c.word(2) == 0 { 3 } else { 0 });
            e.register_double(0x009d_0610, |_, _| ().into_ret());
            e.register_double(0x009c_f570, move |e, a| {
                e.mem.set_u32(a[0] + 0x10, maneuver);
                ().into_ret()
            });
            e.register_double(0x008b_3b90, move |_, _| (case < 4).into_ret());
            e.register_double(0x008b_3960, move |_, _| (case == 0 || case == 4).into_ret());
            e.register_double(0x0057_5650, |e, a| {
                e.mem.set_u32(a[1], a[0]);
                a[1].into_ret()
            });
            e.register_double(0x009a_0ec0, |e, a| {
                let v = e.mem.u32(a[1]);
                e.mem.set_u32(a[0] + 0x20, v);
                ().into_ret()
            });
            for addr in [
                0x009c_d430,
                0x009c_de10,
                0x009c_db00,
                0x009c_df80,
                0x009c_e1d0,
            ] {
                e.register_double(addr, move |e, a| {
                    e.mem.set_u32(a[0] + 0x54, addr);
                    ().into_ret()
                });
            }
            e.register_double(0x009c_fd20, move |_, _| {
                if case == 5 { 4f32 } else { 3.0 }.into_ret()
            });
            e.register_double(0x009c_e560, |_, _| 2f32.into_ret());
            e.register_double(0x0056_7400, |_, _| 1f32.into_ret());
            e.register_double(0x009a_8600, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                a[0].into_ret()
            });
            e.register_double(0x0099_6e60, |e, a| {
                let v = e.mem.u32(a[1]);
                e.mem.set_u32(a[0] + 0x58, v);
                ().into_ret()
            });
            e.register_double(0x0099_6ea0, |e, a| {
                e.mem.set_u32(a[0] + 0x58, 0);
                ().into_ret()
            });
            vec![p]
        })
        .goes_by_address(&[
            0x0099_6de0,
            0x0099_6e00,
            0x009d_0610,
            0x009c_f570,
            0x009c_d430,
            0x009a_8600,
            0x0099_6e60,
            0x009c_fd20,
            0x009c_e560,
            0x0056_7400,
            0x0099_6ea0,
            0x009c_de10,
            0x009c_db00,
            0x008b_3b90,
            0x008b_3960,
            0x009c_df80,
            0x0097_fa50,
            0x008d_7f40,
            0x008d_7f80,
            0x0058_6150,
            0x009c_c490,
            0x0057_5650,
            0x009a_0ec0,
            0x009c_aac0,
            0x009c_e1d0,
        ])
        .run()
        .assert_same();
}

#[test]
fn probe_movement() {
    Diff::new(entry!(0x009c_ff90,melee::probe_movement(Ptr,u32,u32)->u32))
        .family(&engine_core::typed::leaf::LEAVES)
        .family(&engine_typed::ai::AI)
        .family(&engine_typed::game_update::GAME_UPDATE)
        .family(&engine_typed::forms::FORMS)
        .family(&engine_typed::draw_f::DRAW_F)
        .family(&engine_typed::pathing::PATHING)
        .goes_by_address(&[0x00ec_6054])
        .translation_calls_plainly(&[0x0040_19d0])
        .family(&engine_typed::dispatch::DISPATCH)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4]),
            Input::Of(&[0, 1, 2, 3, 4, 5, 6]),
            Input::Flag,
        ])
        .control_words(&[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f])
        .setup(|e, c| {
            for page in [0x0101_1000, 0x0101_2000, 0x0101_e000, 0x011c_f000] {
                e.map(page, 0x1000);
            }
            let direction = c.word(0);
            let case = c.word(1);
            let clear = c.word(2) != 0;
            let limits = e.mem.alloc(0x24);
            let actor = e.mem.alloc(0x200);
            let process = e.mem.alloc(0x100);
            let mover = e.mem.alloc(0x200);
            let vt = e.mem.alloc(0x410);
            e.mem.set_f64(0x0101_1588, 0.5);
            e.mem.set_f64(0x0101_1590, 2.0);
            e.mem.set_f32(0x0101_e340, 32.0);
            e.mem.set_f32(0x0101_e6ec, 64.0);
            e.mem
                .set_f32(0x011c_f96c, if case == 1 { 6.0 } else { 5.0 });
            e.mem.set_u8(limits, u8::from(case >= 2));
            e.mem.set_u8(limits + 1, u8::from(case == 3));
            e.mem.set_u16(limits + 8, if clear { 15 } else { 0 });
            e.mem.set_u32(actor, vt);
            e.mem.set_u32(actor + 0x68, process);
            e.mem.set_u32(actor + 0xa8, vt);
            e.mem.set_u32(actor + 0x190, mover);
            e.mem.set_u32(process, vt);
            e.mem.set_u32(mover, vt);
            e.mem.set_u32(mover + 0x6c, 4);
            e.mem.set_u8(mover + 0x71, u8::from(case != 0));
            e.mem.set_f32(actor + 0x30, 3.0);
            e.mem.set_f32(actor + 0x34, 4.0);
            for slot in [4, 8, 0x20, 0x1f4, 0x2bc, 0x408] {
                e.mem.set_u32(vt + slot, 0x1000 + slot);
            }
            e.register_double(0x1004, move |_, _| {
                match case {
                    4 => 80f32,
                    5 => 20.25,
                    6 => 10.0,
                    _ => 0.0,
                }
                .into_ret()
            });
            e.register_double(0x1008, move |_, _| {
                if case == 2 { 0f32 } else { 20.0 }.into_ret()
            });
            e.register_double(0x1020, move |_, _| if clear { 15u32 } else { 0 }.into_ret());
            e.register_double(0x11f4, move |_, _| (actor + 0x30).into_ret());
            e.register_double(0x12bc, |_, _| 1.0f64.into_ret());
            e.register_double(0x1408, |_, _| true.into_ret());
            e.register_double(0x004a_0c90, |e, a| {
                for (i, v) in [0.0, -1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0]
                    .into_iter()
                    .enumerate()
                {
                    e.mem.set_f32(a[0] + 4 * i as u32, v);
                }
                a[0].into_ret()
            });
            e.register_double(0x006d_cd70, |_, a| a[0].into_ret());
            e.register_double(0x006d_d6f0, |_, _| false.into_ret());
            vec![limits, actor, direction]
        })
        .goes_by_address(&[0x004a_0c90])
        .run()
        .assert_same();
}
