use super::*;
use engine_typed::interface::option_list as options;

fn lists(e: &mut Engine, n: u32) -> Vec<u32> {
    let a = e.mem.alloc(36);
    let b = e.mem.alloc(36);
    e.mem.set_u32(a + 20, 1);
    e.mem.set_u32(b + 20, 2);
    e.register_double(0x00a0_11b0, move |_, args| {
        let st0 = if args[0] == 1 {
            -3.75
        } else {
            [7.25, f64::NAN, f64::INFINITY, 4294967300.0][n as usize]
        };
        Ret {
            st0,
            ..Ret::default()
        }
    });
    vec![a, b]
}

fn list_nodes(e: &mut Engine, n: u32) -> u32 {
    e.map(0x0101_2000, 4096);
    e.map(0x0101_6000, 4096);
    e.mem.set_f32(0x0101_62c0, 0.5);
    let list = e.mem.alloc(36);
    e.mem.set_f32(list + 24, if n == 1 { -1.0 } else { 2.25 });
    if n != 1 {
        e.mem.set_u32(list + 28, 0x0130_0040);
    }
    let vt = e.mem.alloc(4);
    e.mem.set_u32(vt, 0x0130_0080);
    for _ in 0..n {
        let item = e.mem.alloc(12);
        let node = e.mem.alloc(12);
        let tile = e.mem.alloc(8);
        e.mem.set_u32(tile, vt);
        if n != 2 {
            e.mem.set_u32(item, tile);
        }
        let head = e.mem.u32(list);
        e.mem.set_u32(node, head);
        e.mem.set_u32(node + 8, item);
        e.mem.set_u32(list, node);
        e.mem.set_u32(list + 32, item);
    }
    list
}
fn options_fixture(e: &mut Engine, n: u32) -> u32 {
    let list = list_nodes(e, n);
    e.register_double(0x0130_0040, move |_, _| Ret {
        eax: n & 1,
        ..Ret::default()
    });
    for addr in [
        0x00a0_4640,
        0x0130_0080,
        0x004e_d900,
        0x0048_3710,
        0x0040_1030,
        0x00a0_0940,
        0x00a0_12d0,
    ] {
        e.register(addr, |_, _| Ret::default());
    }
    e.register(0x00a0_11b0, |_, _| Ret {
        st0: 1.75,
        ..Ret::default()
    });
    list
}

#[test]
fn navigate() {
    Diff::new(entry!(0x007b_4260,options::navigate(u32,i32)->bool))
        .goes_by_address(&[0x0070_6ff0, 0x0073_ac90, 0x0049_c680, 0x00a0_40a0])
        .family(&engine_core::typed::leaf::LEAVES)
        .family(&engine_typed::multibound::MULTIBOUND)
        .inputs(&[Input::Of(&[0, 1, 2, 15, 16]), Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            let case = c.word(1);
            let list = list_nodes(e, 3);
            let first = e.mem.u32(list);
            let middle = e.mem.u32(first);
            let last = e.mem.u32(middle);
            e.mem.set_u32(list + 4, last);
            e.mem.set_u32(middle + 4, first);
            e.mem.set_u32(last + 4, middle);
            let selected = match case {
                0 => 0,
                1 => e.mem.u32(middle + 8),
                2 => e.mem.u32(first + 8),
                _ => e.mem.u32(last + 8),
            };
            e.mem.set_u32(list + 32, selected);
            e.map(0x011d_8000, 4096);
            e.map(0x011d_a000, 4096);
            let menu = e.mem.alloc(4);
            let vt = e.mem.alloc(16);
            e.mem.set_u32(0x011d_a634, menu);
            e.mem.set_u32(menu, vt);
            e.mem.set_u32(vt + 12, 0x0130_00c0);
            e.register(0x0130_00c0, |_, _| Ret::default());
            e.register(0x0070_6ff0, |_, _| Ret::default());
            e.register(0x0073_ac90, |e, a| Ret {
                eax: e.mem.u32(a[0]) + 8,
                ..Ret::default()
            });
            e.register_double(0x0049_c680, move |_, _| Ret {
                eax: [0, middle, first, last][case as usize],
                ..Ret::default()
            });
            e.register(0x007b_5300, |e, a| Ret {
                eax: e.mem.u32(a[1] + 4),
                ..Ret::default()
            });
            e.register(0x007b_5370, |e, a| Ret {
                eax: e.mem.u32(a[0] + 4) + 8,
                ..Ret::default()
            });
            e.register_double(0x00a0_40a0, move |_, _| Ret {
                eax: u32::from(case != 3),
                ..Ret::default()
            });
            vec![list, c.word(0)]
        })
        .run()
        .assert_same();
}
#[test]
fn connect_lists() {
    Diff::new(entry!(0x007b_4050, options::connect_lists(u32, u32)))
        .family(&interface::INTERFACE)
        .family(&engine_core::typed::leaf::LEAVES)
        .family_with_doubles(&engine_typed::scene::SCENE)
        .goes_by_address(&[
            0x0048_3710,
            0x0040_1030,
            0x00a0_11b0,
            0x00a0_12d0,
            0x00a0_0940,
            0x004e_d900,
        ])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| lists(e, c.word(0)))
        .run()
        .assert_same();
}
#[test]
fn refresh_selection() {
    Diff::new(entry!(0x007b_40d0, options::refresh_selection(u32)))
        .family(&interface::INTERFACE)
        .family(&engine_core::typed::leaf::LEAVES)
        .family_with_doubles(&engine_typed::scene::SCENE)
        .goes_by_address(&[
            0x0048_3710,
            0x0040_1030,
            0x00a0_11b0,
            0x00a0_12d0,
            0x00a0_0940,
            0x004e_d900,
        ])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| vec![options_fixture(e, c.word(0))])
        .run()
        .assert_same();
}
#[test]
fn scroll_options() {
    Diff::new(entry!(0x007b_4530, options::scroll_options(u32, i32)))
        .family(&interface::INTERFACE)
        .family(&engine_core::typed::leaf::LEAVES)
        .family_with_doubles(&engine_typed::scene::SCENE)
        .goes_by_address(&[
            0x0048_3710,
            0x0040_1030,
            0x00a0_11b0,
            0x00a0_12d0,
            0x00a0_0940,
            0x004e_d900,
        ])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| vec![options_fixture(e, c.word(0)), (-3i32) as u32])
        .run()
        .assert_same();
}
#[test]
fn clear_options() {
    Diff::new(entry!(0x007b_45b0, options::clear_options(u32)))
        .family(&interface::INTERFACE)
        .family(&engine_core::typed::leaf::LEAVES)
        .family_with_doubles(&engine_typed::scene::SCENE)
        .goes_by_address(&[
            0x0048_3710,
            0x0040_1030,
            0x00a0_11b0,
            0x00a0_12d0,
            0x00a0_0940,
            0x004e_d900,
        ])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| vec![options_fixture(e, c.word(0))])
        .run()
        .assert_same();
}

fn option_creation(e: &mut Engine, case: u32) -> Vec<u32> {
    e.map(0x011d_a000, 4096);
    let list = options_fixture(e, 0);
    let menu = e.mem.alloc(128);
    let tile = e.mem.alloc(64);
    let item = e.mem.alloc(12);
    let node = e.mem.alloc(12);
    e.mem.set_u32(node + 8, item);
    if case != 1 {
        e.mem.set_u32(0x011d_a634, menu);
    }
    if case != 2 {
        e.mem.set_u32(menu + 120, tile);
    }
    if case != 3 {
        e.mem.set_u32(list + 20, tile);
    }
    if case == 5 {
        e.mem.set_u32(list + 32, item);
    }
    e.register_double(0x0040_1000, move |_, _| Ret {
        eax: if case == 6 { 0 } else { item },
        ..Ret::default()
    });
    e.register_double(0x00a1_ddb0, move |_, _| Ret {
        eax: tile,
        ..Ret::default()
    });
    e.register_double(0x0049_c680, move |_, _| Ret {
        eax: node,
        ..Ret::default()
    });
    e.register(0x007b_5300, |_, _| Ret::default());
    e.register(0x00ec_62c0, |_, _| Ret {
        eax: 2,
        ..Ret::default()
    });
    e.register(0x0040_4010, |_, _| Ret {
        st0: 3.25,
        ..Ret::default()
    });
    for addr in [
        0x00a0_1350,
        0x0070_0320,
        0x004e_d8c0,
        0x007b_5330,
        0x0040_37b0,
        0x0040_37d0,
    ] {
        e.register(addr, |_, _| Ret::default());
    }
    e.register(0x0040_6f60, |e, a| {
        e.mem.set_u32(a[0], a[2]);
        Ret::default()
    });
    vec![
        list,
        if case == 0 { 0 } else { 123 },
        456,
        if case == 5 { 7 } else { 2 },
        if case == 5 { node } else { 0 },
    ]
}

const CREATION_CALLS: &[u32] = &[
    0x0040_6f60,
    0x0040_1000,
    0x00a1_ddb0,
    0x0049_c680,
    0x00ec_62c0,
    0x0040_4010,
    0x00a0_1350,
    0x0070_0320,
    0x004e_d8c0,
    0x007b_5330,
    0x0040_37b0,
    0x0040_37d0,
    0x00a0_11b0,
    0x00a0_12d0,
    0x00a0_0940,
    0x00a0_4640,
];

#[test]
fn add_option() {
    Diff::new(entry!(0x007b_4650,options::add_option(Ptr,u32,u32,u32,u32)->Ptr))
        .family(&interface::INTERFACE)
        .family(&engine_core::typed::leaf::LEAVES)
        .family_with_doubles(&engine_typed::scene::SCENE)
        .goes_by_address(CREATION_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
        .expect_stops(|c| c.word(0) == 6)
        .setup(|e, c| option_creation(e, c.word(0)))
        .run()
        .assert_same();
}

#[test]
fn add_submenu() {
    Diff::new(entry!(0x007b_3bb0,options::add_submenu(Ptr,u32,Ptr)->Ptr))
        .family(&interface::INTERFACE)
        .family(&engine_core::typed::leaf::LEAVES)
        .family_with_doubles(&engine_typed::scene::SCENE)
        .goes_by_address(CREATION_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, c| {
            let args = option_creation(e, c.word(0));
            let child = e.mem.alloc(36);
            e.mem.set_u32(child + 20, 123);
            vec![args[0], args[1], child]
        })
        .run()
        .assert_same();
}

#[test]
fn remove_option() {
    Diff::new(entry!(0x007b_3dd0, options::remove_option(u32, u32)))
        .goes_by_address(&[0x0070_6ff0, 0x007b_3fa0])
        .family(&engine_core::typed::leaf::LEAVES)
        .family_with_doubles(&engine_typed::scene::SCENE)
        .family(&engine_typed::multibound::MULTIBOUND)
        .goes_by_address(&[
            0x0048_3710,
            0x0040_1030,
            0x0057_c730,
            0x00a0_11b0,
            0x00a0_12d0,
            0x00a0_0940,
            0x00a0_4640,
        ])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            let case = c.word(0);
            let list = options_fixture(e, if case == 0 { 0 } else { 3 });
            e.map(0x011d_8000, 4096);
            if case != 0 {
                let first = e.mem.u32(list);
                let second = e.mem.u32(first);
                let last = e.mem.u32(second);
                for (id, node) in [(1, first), (2, second), (3, last)] {
                    let item = e.mem.u32(node + 8);
                    e.mem.set_u32(item + 4, id);
                    let tile = e.mem.alloc(48);
                    e.mem.set_u32(tile, e.mem.u32(e.mem.u32(item)));
                    e.mem.set_u32(item, tile);
                    if case == 3 && id == 3 {
                        e.mem.set_u32(list + 32, item);
                    }
                }
                e.mem.set_u32(list + 4, last);
            }
            e.register(0x007b_5370, |e, a| Ret {
                eax: e.mem.u32(a[0] + 4) + 8,
                ..Ret::default()
            });
            for addr in [0x0070_6ff0, 0x007b_3fa0, 0x0057_c730, 0x007b_5300] {
                e.register(addr, |_, _| Ret::default());
            }
            vec![list, case]
        })
        .run()
        .assert_same();
}
