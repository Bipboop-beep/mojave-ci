//! Combat group construction, destruction and membership.
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::typed::leaf::LEAVES;
use engine_typed::ai::group;

#[test]
fn destroy() {
    Diff::new(entry!(0x0098_5f90, group::destroy(Ptr)))
        .family(&LEAVES)
        .family(&engine_typed::ai::AI)
        .family(&engine_typed::pathing::PATHING)
        .family(&engine_typed::scripts::SCRIPTS)
        .family(&engine_typed::draw_f::DRAW_F)
        .family(&engine_typed::dispatch::DISPATCH)
        .family(&engine_typed::interface::INTERFACE)
        .inputs(&[
            Input::Of(&[0, 1, 3]),
            Input::Of(&[0, 2]),
            Input::Of(&[0, 1, 3]),
            Input::Flag,
        ])
        .setup(|e, c| {
            let group = e.mem.alloc(0x180);
            e.map(0x011f_1000, 0x1000);
            let manager = e.mem.alloc(0x40);
            e.mem.set_u32(0x011f_1958, manager);
            for (offset, count, stride) in [
                (8, c.word(0), 0x68),
                (0x18, c.word(1), 0x14),
                (0x138, c.word(2), 4),
            ] {
                if count == 0 {
                    continue;
                }
                let array = e.mem.alloc(stride * count);
                e.mem.set_u32(group + offset + 4, array);
                e.mem.set_u32(group + offset + 8, count);
                e.mem.set_u32(group + offset + 12, count);
                for i in 0..count {
                    let object = e.mem.alloc(0x20);
                    e.mem.set_u32(array + i * stride, object);
                }
            }
            // The manager's actor map has one empty bucket.
            let map = e.mem.alloc(12);
            let vt = e.mem.alloc(8);
            let buckets = e.mem.alloc(4);
            e.mem.set_u32(manager + 0x10, map);
            e.mem.set_u32(map, vt);
            e.mem.set_u32(map + 8, buckets);
            e.mem.set_u32(vt + 4, 0x1010);
            e.register_double(0x1010, |_, _| 0u32.into_ret());
            e.map(0x0108_d000, 0x1000);
            for table in [
                0x0108_d6f4,
                0x0108_d708,
                0x0108_d71c,
                0x0108_d730,
                0x0108_d744,
            ] {
                e.mem.set_u32(table + 8, 0x1020);
            }
            let shrink = c.word(3) != 0;
            e.register_double(0x00aa_4060, move |e, _| {
                if shrink {
                    e.mem.set_u32(group + 0x140, 0);
                }
                ().into_ret()
            });
            for addr in [0x0098_78b0, 0x1020] {
                e.register_double(addr, |_, _| ().into_ret());
            }
            vec![group]
        })
        .run()
        .assert_same();
}

#[test]
fn construct() {
    Diff::new(entry!(0x0098_5d10, group::construct(Ptr, u32) -> Ptr))
        .family(&LEAVES)
        .family(&engine_typed::ai::AI)
        .family(&engine_typed::animation::ANIMATION)
        .family(&engine_typed::cell_refs::CELL_REFS)
        .family(&engine_typed::dispatch::DISPATCH)
        .family(&engine_typed::forms::FORMS)
        .family(&engine_typed::pathing::PATHING)
        .inputs(&[Input::Of(&[0, 7, u32::MAX]), Input::Of(&[0, 0xabab_abab])])
        .setup(|e, c| {
            let group = e.mem.alloc(0x15c);
            for offset in (0..0x15c).step_by(4) {
                e.mem.set_u32(group + offset, c.word(1));
            }
            for page in [0x0101_2000, 0x0108_d000, 0x011f_4000] {
                e.map(page, 0x1000);
            }
            e.mem.set_f32(0x0101_2054, -1.0);
            e.mem.set_f32(0x0108_d540, f32::MAX);
            for offset in [0, 4, 8] {
                e.mem.set_u32(0x011f_426c + offset, 0x3f80_0000 + offset);
            }
            vec![group, c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn update() {
    use engine_typed::ai::combat_coordination::CombatGroup;
    // The full strategy, search and clustering routines have separate tests.
    // Leave them at the address boundary so the strength inputs stay independent.
    Diff::new(entry!(0x0098_6150, group::update(Ptr<CombatGroup>)))
        .family(&LEAVES)
        .family(&engine_typed::game_update::GAME_UPDATE)
        .goes_by_address(&[
            0x0098_ce80,
            0x008d_7f80,
            0x0098_cf70,
            0x0098_d030,
            0x008d_7f40,
            0x0098_d1a0,
            0x0098_a580,
            0x0098_c870,
            0x0099_0890,
            0x0098_d2c0,
            0x0097_fa50,
            0x0097_ef30,
        ])
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5]),
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 0x3f00_0000, 0x3f80_0000, 0x4000_0000, 0x7fc0_0000]),
            Input::Of(&[0, 0x3f80_0000, 0xbf80_0000, 0x7fc0_0000]),
        ])
        .setup(|e, c| {
            for page in [
                0x0101_2000,
                0x0101_6000,
                0x011c_e000,
                0x011c_f000,
                0x011f_1000,
            ] {
                e.map(page, 0x1000);
            }
            e.mem.set_f32(0x011f_1bf0, 10.0);
            e.mem.set_f32(0x0101_62c0, 0.25);
            e.mem.set_f32(0x011c_fe88, 3.0);
            e.mem.set_f32(0x011c_eb48, 4.0);
            e.mem.set_f32(0x011c_ee70, 0.5);
            e.mem.set_f32(0x011c_f948, 2.0);
            let group = e.mem.alloc(0x15c);
            let mode = c.word(0);
            e.mem.set_u32(group + 0x20, c.word(1));
            e.mem
                .set_u8(group + 0x154, if mode == 0 { 1 } else { 0xff });
            e.mem.set_u32(group + 0xd0, u32::from(mode == 2));
            e.mem
                .set_f32(group + 0xac, if mode % 2 == 0 { 1.0 } else { 20.0 });
            e.mem
                .set_f32(group + 0x54, if mode < 3 { 20.0 } else { 1.0 });
            e.mem.set_f32(
                group + 0xbc,
                match mode {
                    3 => 20.0,
                    4 | 5 => 1.0,
                    _ => 0.0,
                },
            );
            e.mem.set_u32(group + 0xc0, c.word(2));
            e.mem.set_u32(group + 0xc8, c.word(3));
            for addr in [
                0x0098_ce80,
                0x0098_cf70,
                0x0098_d030,
                0x0098_d1a0,
                0x0098_a580,
                0x0098_c870,
                0x0098_d2c0,
            ] {
                e.register_double(addr, |_, _| ().into_ret());
            }
            vec![group]
        })
        .run()
        .assert_same();
}

#[test]
fn add_member() {
    // Exercise duplicate, ineligible, hostile and admitted actors, with and without a node.
    Diff::new(entry!(0x0098_67d0, group::add_member(Ptr, Ptr) -> bool))
        .family(&LEAVES)
        .family(&engine_typed::game_update::GAME_UPDATE)
        .family(&engine_typed::scripts::SCRIPTS)
        .goes_by_address(&[
            0x0098_6a80,
            0x0098_6aa0,
            0x0098_65b0,
            0x0098_6950,
            0x0098_f180,
            0x0099_2700,
            0x004b_6360,
            0x0097_f220,
        ])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6]), Input::Flag])
        .setup(|e, c| {
            let mode = c.word(0);
            let actor = e.mem.alloc(0x20);
            let vt = e.mem.alloc(0x200);
            e.mem.set_u32(actor, vt);
            e.mem.set_u32(actor + 12, 0x4321);
            e.mem.set_u32(vt + 0x1d0, 0x1010);
            e.mem.set_u32(vt + 0x130, 0x1020);
            let group = e.mem.alloc(0x15c);
            e.mem.set_u32(group, 13);
            for page in [0x0101_2000, 0x011f_1000, 0x0120_3000] {
                e.map(page, 0x1000);
            }
            e.mem.set_f32(0x0101_2054, -1.0);
            e.mem.set_u32(0x011f_1958, 0x1000);
            e.mem.set_u8(0x011f_187c, u8::from(mode >= 5));
            for (offset, value) in [(0, 0.25), (4, 0.5), (8, 1.0)] {
                e.mem.set_f32(0x0120_3288 + offset, value);
            }
            for (addr, answer) in [
                (0x0098_6a80, mode == 1),
                (0x0098_6aa0, mode != 2),
                (0x0098_65b0, mode == 3),
                (0x0047_4cb0, c.word(1) != 0),
            ] {
                e.register_double(addr, move |_, _| u32::from(answer).into_ret());
            }
            for addr in [0x0055_d520, 0x1020, 0x005b_5e40, 0x0099_2700] {
                e.register_double(addr, |_, _| 0u32.into_ret());
            }
            e.register_double(0x1010, move |_, _| {
                (if mode == 6 { 0xfeedu32 } else { 0 }).into_ret()
            });
            e.register_double(0x0098_f180, |e, a| {
                let actor = e.mem.u32(a[1]);
                e.mem.set_u32(a[0] + 8, 1);
                actor.into_ret()
            });
            e.register_double(0x004b_6360, move |e, a| {
                for off in [0, 4, 8] {
                    e.mem.set_u32(actor + 0x10 + off, e.mem.u32(a[1] + off));
                }
                ().into_ret()
            });
            vec![group, if mode == 0 { 0 } else { actor }]
        })
        .goes_by_address(&[0x0055_d520])
        .run()
        .assert_same();
}

#[test]
fn should_drop() {
    use engine_typed::ai::combat_coordination::{CombatGroup, CombatTarget};
    Diff::new(entry!(
        0x0098_7220,
        group::should_drop(Ptr<CombatGroup>, Ptr<CombatTarget>) -> bool
    ))
    .family(&LEAVES)
    .family(&engine_typed::game_update::GAME_UPDATE)
    .family(&engine_typed::cell_refs::CELL_REFS)
    .family(&engine_typed::dispatch::DISPATCH)
    .family(&engine_typed::multibound::MULTIBOUND)
    .family(&engine_typed::pathing::PATHING)
    .goes_by_address(&[0x0098_a2e0, 0x0098_9880, 0x004a_7bd0])
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Flag,
    ])
    .setup(|e, c| {
        let mode = c.word(0);
        let search = c.word(1);
        let near = c.word(2) != 0;
        let group = e.mem.alloc(0x15c);
        let target = e.mem.alloc(0x68);
        let actor = e.mem.alloc(0x110);
        let vt = e.mem.alloc(0x300);
        let handler = e.mem.alloc(0x20);
        for page in [
            0x0101_2000,
            0x0108_d000,
            0x011c_e000,
            0x011c_f000,
            0x011f_1000,
        ] {
            e.map(page, 0x1000);
        }
        e.mem.set_f32(0x011f_1bf0, 20.0);
        e.mem.set_f32(0x0108_d540, f32::MAX);
        for (addr, value) in [
            (0x011c_e290, 15.0),
            (0x011c_e750, 5.0),
            (0x011c_e38c, 70.0),
            (0x011c_e744, 4.0),
            (0x011c_f368, 8.0),
            (0x011c_f3fc, 30.0),
            (0x011c_f0a4, 4.0),
            (0x011c_f3b4, 2.0),
        ] {
            e.mem.set_f32(addr + 4, value);
        }
        e.mem.set_u32(0x011c_ef54, 2);
        e.mem.set_u32(group + 0x14c, u32::from(mode < 3));
        e.mem.set_u32(group + 0xd0, search);
        e.mem.set_u32(group + 0xd4, handler);
        e.mem.set_f32(handler + 0x18, if near { 0.0 } else { 1.0 });
        e.mem.set_f32(group + 0xe8, 19.0);
        e.mem.set_u32(target, actor);
        e.mem.set_u16(target + 0x4a, u16::from(mode != 3));
        e.mem.set_f32(
            target + 0x50,
            match mode {
                0 => 0.0,
                1 => 10.0,
                5 => -f32::MAX,
                _ => 15.0,
            },
        );
        e.mem.set_f32(
            target + 0x58,
            if mode == 3 || mode == 4 { 1.0 } else { 16.0 },
        );
        e.mem.set_u32(actor, vt);
        e.mem.set_u32(actor + 0x108, if mode == 6 { 3 } else { 0 });
        e.mem.set_u32(vt + 0x22c, 0x1010);
        e.mem.set_u32(vt + 0x2e8, 0x1020);
        e.register_double(0x1010, move |_, _| u32::from(mode != 7).into_ret());
        e.register_double(0x1020, move |_, _| u32::from(mode == 8).into_ret());
        e.register_double(0x0098_9880, move |_, _| u32::from(near).into_ret());
        vec![group, target]
    })
    .run()
    .assert_same();
}

#[test]
fn merge() {
    Diff::new(entry!(0x0098_7530, group::merge(Ptr, Ptr) -> bool))
        .family(&LEAVES)
        .family(&engine_typed::extra_data::EXTRA_DATA)
        .family(&engine_typed::scripts::SCRIPTS)
        .family(&engine_typed::pathing::PATHING)
        .goes_by_address(&[
            0x0096_a2b0,
            0x0098_66d0,
            0x0098_77c0,
            0x0098_de60,
            0x007c_b2e0,
            0x0098_77e0,
            0x0098_67d0,
            0x0098_65f0,
            0x0098_5980,
            0x0098_6410,
            0x0098_65d0,
            0x0098_5520,
            0x0098_7800,
        ])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6]), Input::Flag, Input::Flag])
        .setup(|e, c| {
            let mode = c.word(0);
            let group = e.mem.alloc(0x15c);
            let source = e.mem.alloc(0x15c);
            let actor = e.mem.alloc(0x20);
            let vt = e.mem.alloc(0x400);
            e.mem.set_u32(actor, vt);
            e.mem.set_u32(actor + 12, 0x3456);
            e.mem.set_u32(vt + 0x130, 0x1010);
            e.mem.set_u32(vt + 0x3fc, 0x1020);
            e.mem
                .set_u8(source + 0x154, if c.word(1) == 0 { 0xff } else { 1 });
            if mode != 0 {
                for array in [group + 8, source + 8, source + 0x18] {
                    let record = e.mem.alloc(0x68);
                    e.mem.set_u32(record, actor);
                    e.mem.set_u32(array + 4, record);
                    e.mem.set_u32(array + 8, 1);
                }
            }
            if c.word(2) != 0 {
                e.mem.set_u32(source + 0x140, 2);
            }
            e.register_double(0x0098_66d0, move |_, a| {
                u32::from(!((mode == 1 && a[0] == group) || (mode == 2 && a[0] == source)))
                    .into_ret()
            });
            e.register_double(0x0098_de60, |_, a| (0x1234 + a[1]).into_ret());
            e.register_double(0x007c_b2e0, |e, a| {
                let item = e.mem.u32(a[1]);
                e.mem.set_u32(a[0] + 8, item);
                0u32.into_ret()
            });
            for addr in [
                0x0098_77e0,
                0x0098_5980,
                0x0098_5520,
                0x005b_5e40,
                0x1010,
                0x1020,
            ] {
                e.register_double(addr, |_, _| 0u32.into_ret());
            }
            e.register_double(0x0098_67d0, move |_, _| u32::from(mode != 3).into_ret());
            e.register_double(0x0098_6410, move |_, _| u32::from(mode != 4).into_ret());
            for addr in [0x0098_65f0, 0x0098_65d0] {
                let record = if mode == 5 { 0 } else { e.mem.alloc(0x68) };
                e.register_double(addr, move |_, _| record.into_ret());
            }
            vec![group, source]
        })
        .run()
        .assert_same();
}

fn avoidance_world(e: &mut Engine, c: &Case, route: bool) -> Vec<u32> {
    e.map(0x011f_4000, 0x1000);
    e.register(0x00fd_f1c0, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], n);
        n.into_ret()
    });
    for page in [0x0101_6000, 0x011c_e000, 0x011c_f000] {
        e.map(page, 0x1000);
    }
    for (address, value) in [
        (0x0101_62c0, 2.0),
        (0x011c_ea54, 2.0),
        (0x011c_f384, 1.0),
        (0x011c_e904, 3.0),
        (0x011c_eb30, 4.0),
        (0x011c_e64c, 5.0),
        (0x011c_fcfc, 6.0),
    ] {
        e.mem.set_f32(address, value);
    }
    let group = e.mem.alloc(0x15c);
    let targets = e.mem.alloc(3 * 0x68);
    e.mem.set_u32(group + 12, targets);
    e.mem.set_u32(group + 16, c.word(0));
    let vt = e.mem.alloc(0x200);
    e.mem.set_u32(vt + 0x1f4, 0x1010);
    let actor = e.mem.alloc(0x20);
    e.mem.set_u32(actor, vt);
    for (i, x) in [(0, 1.0), (1, 2.0), (2, 0.5)] {
        let other = e.mem.alloc(0x20);
        e.mem.set_u32(other, vt);
        e.mem.set_f32(other + 4, x);
        e.mem.set_u32(targets + i * 0x68, other);
    }
    e.register_double(0x1010, |_, a| (a[0] + 4).into_ret());
    e.register_double(0x0057_5650, |e, a| {
        e.mem.set_u32(a[1], e.mem.u32(a[0] + 4));
        a[1].into_ret()
    });
    e.register_double(0x0052_7a40, |e, a| {
        let x = e.mem.f32(a[0]) - e.mem.f32(a[1]);
        (x * x).into_ret()
    });
    e.register_double(0x00aa_13e0, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register_double(0x0090_5450, move |e, a| {
        let size = e.mem.u32(a[0] + 8);
        e.mem.set_u32(a[0] + 8, size + 1);
        for offset in [0, 4, 8, 12, 16] {
            e.mem
                .set_u32(group + 0x40 + 20 * size + offset, e.mem.u32(a[1] + offset));
        }
        size.into_ret()
    });
    let array = if c.word(1) == 0 { 0 } else { e.mem.alloc(0x18) };
    if route {
        let exclude = if c.word(2) == 0 {
            0
        } else {
            e.mem.u32(targets)
        };
        vec![group, actor, actor + 4, c.word(3), array, exclude]
    } else {
        vec![group, actor, array]
    }
}

#[test]
fn avoid_route() {
    Diff::new(entry!(0x0098_92a0, group::avoid_route(Ptr, Ptr, Ptr, f32, Ptr, Ptr) -> Ptr))
        .family(&LEAVES)
        .family(&engine_typed::scripts::SCRIPTS)
        .family(&engine_typed::game_update::GAME_UPDATE)
        .family(&engine_typed::dispatch::DISPATCH)
        .family(&engine_typed::pathing::PATHING)
        .goes_by_address(&[0x0096_8630, 0x0057_5650, 0x00aa_13e0, 0x0090_5450])
        .inputs(&[
            Input::Of(&[0, 1, 3]),
            Input::Flag,
            Input::Flag,
            Input::Of(&[0x4000_0000, 0x7fc0_0000]),
        ])
        .setup(|e, c| avoidance_world(e, c, true))
        .run()
        .assert_same();
}

#[test]
fn avoid_nearby() {
    Diff::new(entry!(0x0098_95a0, group::avoid_nearby(Ptr, Ptr, Ptr) -> Ptr))
        .family(&LEAVES)
        .family(&engine_typed::scripts::SCRIPTS)
        .family(&engine_typed::game_update::GAME_UPDATE)
        .family(&engine_typed::dispatch::DISPATCH)
        .family(&engine_typed::pathing::PATHING)
        .goes_by_address(&[
            0x0096_8630,
            0x0057_5650,
            0x00aa_13e0,
            0x0090_5450,
            0x0052_7a40,
        ])
        .inputs(&[
            Input::Of(&[0, 1, 3]),
            Input::Flag,
            Input::Flag,
            Input::Of(&[0x4000_0000, 0x7fc0_0000]),
        ])
        .setup(|e, c| avoidance_world(e, c, false))
        .run()
        .assert_same();
}

#[test]
fn intersect() {
    Diff::new(entry!(0x0098_99a0, group::intersect(Ptr) -> bool))
        .translation_calls_plainly(&[0x0040_19d0])
        .family(&LEAVES)
        .family(&engine_typed::ai::AI)
        .family(&engine_typed::scripts::SCRIPTS)
        .family(&engine_typed::pathing::PATHING)
        .family(&engine_typed::dispatch::DISPATCH)
        .family(&engine_typed::cell_refs::CELL_REFS)
        .family(&engine_typed::animation::ANIMATION)
        .goes_by_address(&[0x00ec_6054])
        .inputs(&[
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0, 1, 2]),
        ])
        .setup(|e, c| {
            for page in [
                0x0101_2000,
                0x0101_7000,
                0x0102_6000,
                0x0105_1000,
                0x011f_4000,
            ] {
                e.map(page, 0x1000);
            }
            e.mem.set_f64(0x0101_7cf8, 1.0e-6);
            e.mem.set_f64(0x0102_6998, 0.33);
            e.mem.set_f64(0x0105_1680, 0.67);
            let group = e.mem.alloc(0x15c);
            let vt = e.mem.alloc(0x200);
            e.mem.set_u32(vt + 0x1f4, 0x1010);
            e.register_double(0x1010, |_, a| (a[0] + 4).into_ret());
            let (members, targets) = match c.word(2) {
                0 => ([0.0, 2.0, 4.0], [10.0, 12.0, 14.0]),
                1 => ([0.0, 100.0, 30.0], [20.0, 30.0, 40.0]),
                _ => ([1.0; 3], [1.0; 3]),
            };
            for (offset, stride, count, points) in [
                (0x18, 0x14, c.word(0), members),
                (8, 0x68, c.word(1), targets),
            ] {
                let array = e.mem.alloc(3 * stride);
                e.mem.set_u32(group + offset + 4, array);
                e.mem.set_u32(group + offset + 8, count);
                for (i, x) in (0u32..).zip(points) {
                    let actor = e.mem.alloc(16);
                    e.mem.set_u32(actor, vt);
                    e.mem.set_f32(actor + 4, x);
                    e.mem.set_u32(array + i * stride, actor);
                }
            }
            vec![group]
        })
        .run()
        .assert_same();
}

/// Three-byte references with the created-form bit set bypass the saved form table.
fn saved_group(version: u32, roster: bool, search: bool, strategy: u8) -> Vec<u8> {
    let mut data = Vec::new();
    // ReadData consumes one separator after every field, including variable counts.
    let mut field = |bytes: &[u8]| {
        data.extend_from_slice(bytes);
        data.push(b'|');
    };
    let form = [0x80, 0, 7];
    let count = [if roster { 4 } else { 0 }];
    field(&count);
    if roster {
        field(&[1; 16]);
        field(&[1; 4]);
    }
    field(&count);
    if roster {
        field(&form);
        for size in [4, 2, 2, 1, 1] {
            field(&[0; 4][..size]);
        }
        for _ in 0..if version >= 14 { 4 } else { 3 } {
            field(&[0; 12]);
            field(&form);
        }
        for _ in 0..if version >= 13 { 6 } else { 5 } {
            field(&[0; 4]);
        }
    }
    field(&count);
    if roster {
        field(&form);
        for _ in 0..3 {
            field(&[0; 4]);
        }
        field(&[0]);
    }
    field(&[strategy]);
    field(&[1]);
    // Fifteen timers, strategy index and timestamp.
    for _ in 0..32 {
        field(&[0; 4]);
    }
    field(&u32::from(search).to_le_bytes());
    if search {
        field(&form);
        field(&[0; 12]);
        for _ in 0..4 {
            field(&[0; 4]);
        }
        if version >= 5 {
            field(&2.5f32.to_le_bytes());
        }
        field(&[0; 12]);
        field(&form);
        field(&4.0f32.to_le_bytes());
        field(&count);
        if roster {
            field(&[0; 12]);
            field(&form);
            field(&3.0f32.to_le_bytes());
            field(&form);
            field(&6.0f32.to_le_bytes());
        }
        field(&count);
        if roster {
            field(&form);
            field(&form);
            field(&[1]);
            field(&[0]);
            field(&[1]);
        }
        field(&[0]);
    }
    for value in [0.0f32, 0.0, 1.0, 2.0, 3.0, 4.0, 0.0, 0.0] {
        field(&value.to_le_bytes());
    }
    field(&[1]);
    data
}

#[test]
fn load() {
    Diff::new(entry!(0x0098_e3d0, group::load(Ptr, Ptr)))
        .family(&LEAVES)
        .family(&engine_typed::interface::INTERFACE)
        .family(&engine_typed::ai::AI)
        .family(&engine_typed::forms::FORMS)
        .family(&engine_typed::save::SAVE)
        .family(&engine_typed::crt::CRT)
        .family(&engine_typed::pathing::PATHING)
        .family(&engine_typed::cell_refs::CELL_REFS)
        .family(&engine_typed::dispatch::DISPATCH)
        .inputs(&[
            Input::Of(&[4, 5, 13, 14]),
            Input::Flag,
            Input::Flag,
            Input::Of(&[0xff, 2]),
        ])
        .setup(|e, c| {
            let version = c.word(0);
            let roster = c.word(1) != 0;
            let search = c.word(2) != 0;
            let bytes = saved_group(version, roster, search, c.word(3).to_le_bytes()[0]);
            for page in [
                0x0108_e000,
                0x011f_1000,
                0x011f_4000,
                0x011c_5000,
                0x0101_2000,
            ] {
                e.map(page, 0x1000);
            }
            e.mem.set_f32(0x0108_e360, f32::MAX);
            e.mem.set_f32(0x011f_1bf0, 10.0);
            e.mem.set_u32(0x011f_18b4 + 8, 0x7777);
            e.register_double(0x00aa_3e40, |e, a| e.mem.alloc(a[1]).into_ret());
            let buffer = e.mem.alloc(16);
            let vt = e.mem.alloc(4);
            e.mem.set_u32(buffer, vt);
            e.mem.set_u32(vt, 0x1010);
            e.register_double(0x1010, move |_, _| version.into_ret());
            let size = u32::try_from(bytes.len()).unwrap();
            let data = e.mem.alloc(size);
            e.mem.write(data, &bytes);
            e.mem.set_u32(buffer + 4, data);
            e.mem.set_u32(buffer + 8, size);
            let group = e.mem.alloc(0x15c);
            e.mem.set_u32(group + 0x28, 0xabcd);
            if roster {
                for (offset, stride) in [
                    (8, 0x68),
                    (0x18, 0x14),
                    (0x138, 4),
                    (0x110, 0x1c),
                    (0x120, 12),
                ] {
                    let array = e.mem.alloc(stride);
                    e.mem.set_u32(group + offset + 4, array);
                    e.mem.set_u32(group + offset + 8, 1);
                    e.mem.set_u32(group + offset + 12, 1);
                }
            }
            vec![group, buffer]
        })
        .run()
        .assert_same();
}

#[test]
fn init_load() {
    Diff::new(entry!(0x0098_e990, group::init_load(Ptr, u32)))
        .family(&LEAVES)
        .family(&engine_typed::pathing::PATHING)
        .goes_by_address(&[
            0x0096_a2b0,
            0x0098_5930,
            0x0098_ef10,
            0x0098_f1f0,
            0x0099_2a50,
            0x0097_ef30,
            0x0048_39c0,
            0x00ec_43fb,
            0x0098_ce80,
        ])
        .inputs(&[Input::Of(&[0, 1, 3]), Input::Of(&[0, 1, 2]), Input::Flag])
        .setup(|e, c| {
            let group = e.mem.alloc(0x15c);
            e.map(0x011f_1000, 0x1000);
            e.mem.set_u32(0x011f_1958, 0x1234);
            e.mem.set_u32(group + 0xd0, u32::from(c.word(1) != 0));
            if c.word(1) == 2 {
                e.mem.set_u32(group + 0xec, 7);
            }
            for (off, stride, remove) in [(8, 0x68, 0x0098_ef10), (0x18, 0x14, 0x0098_f1f0)] {
                let array = e.mem.alloc(3 * stride);
                e.mem.set_u32(group + off + 4, array);
                e.mem.set_u32(group + off + 8, c.word(0));
                for (i, id) in [(0, 7), (1, 0), (2, 9)] {
                    e.mem.set_u32(array + i * stride, id);
                }
                e.register_double(remove, move |e, a| {
                    let size = e.mem.u32(a[0] + 8);
                    for i in a[1] + 1..size {
                        let value = e.mem.u32(array + i * stride);
                        e.mem.set_u32(array + (i - 1) * stride, value);
                    }
                    e.mem.set_u32(a[0] + 8, size - 1);
                    ().into_ret()
                });
            }
            let missing = c.word(2) != 0;
            e.register_double(0x0048_39c0, move |_, a| {
                (if missing && a[0] == 7 {
                    0
                } else {
                    a[0] + 0x1000
                })
                .into_ret()
            });
            e.register_double(0x00ec_43fb, |_, a| a[0].into_ret());
            for addr in [0x0099_2a50, 0x0098_ce80] {
                e.register_double(addr, |_, _| ().into_ret());
            }
            vec![group, 0x7654]
        })
        .run()
        .assert_same();
}
