use engine_core::typed::{
    diff::{Diff, Input},
    leaf::LEAVES,
};
use engine_core::{entry, Engine, Ptr, Ret};
use engine_typed::havok::{zone_target as zone, HAVOK};

fn chain(e: &mut Engine) -> u32 {
    let first = e.mem.alloc(32);
    let second = e.mem.alloc(32);
    e.mem.set_u32(first + 8, second + 4);
    e.mem.set_u32(first + 12, 10);
    e.mem.set_u32(second + 12, 20);
    first
}

#[test]
fn find_link() {
    Diff::new(entry!(0x0062_0810,zone::find_link(Ptr,u32)->u32))
        .family(&HAVOK)
        .family(&LEAVES)
        .inputs(&[Input::Of(&[0, 10, 20, 30])])
        .setup(|e, c| vec![if c.word(0) == 0 { 0 } else { chain(e) + 4 }, c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn find_target_entry() {
    Diff::new(entry!(0x0062_0300,zone::find_target_entry(Ptr,u32)->u32))
        .family(&HAVOK)
        .family(&LEAVES)
        .inputs(&[Input::Of(&[10, 20, 30])])
        .setup(|e, c| vec![chain(e), c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn ensure_target_entry() {
    Diff::new(entry!(0x0062_0260,zone::ensure_target_entry(Ptr,u32,u32)->u32))
        .family(&HAVOK)
        .family(&LEAVES)
        .family(&engine_typed::ai::AI)
        .inputs(&[Input::Of(&[0, 10, 20, 30, 40])])
        .setup(|e, c| {
            let key = c.word(0);
            let owner = e.mem.alloc(8);
            let table = e.mem.alloc(8);
            e.mem.set_u32(owner, table);
            e.mem.set_u32(table + 4, 0x0130_0040);
            if key != 0 {
                let head = chain(e);
                e.mem.set_u32(owner + 4, head);
            }
            e.register_double(0x0130_0040, move |e, a| {
                if key == 40 {
                    e.mem.set_u32(a[0] + 4, 0);
                }
                let item = e.mem.alloc(32);
                e.mem.set_u32(item + 12, a[2]);
                Ret {
                    eax: item,
                    ..Ret::default()
                }
            });
            vec![owner, 77, key]
        })
        .run()
        .assert_same();
}

#[test]
fn assign_target_member() {
    Diff::new(entry!(0x0062_05c0, zone::assign_target_member(Ptr, u32)))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 17, u32::MAX])])
        .setup(|e, c| {
            e.register(0x004a_3f10, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                Ret::default()
            });
            vec![e.mem.alloc(36), c.word(0)]
        })
        .goes_by_address(&[0x004a_3f10])
        .run()
        .assert_same();
}

#[test]
fn initialize_link() {
    Diff::new(entry!(0x0062_0720,zone::initialize_link(Ptr,u32,u32)->Ptr))
        .family(&HAVOK)
        .inputs(&[Input::Word, Input::Word])
        .max_cases(40)
        .setup(|e, c| {
            let link = e.mem.alloc(16);
            for offset in [0, 4, 8, 12] {
                e.mem.set_u32(link + offset, u32::MAX);
            }
            vec![link, c.word(0), c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn update_link_flags() {
    Diff::new(entry!(0x0062_0760, zone::update_link_flags(Ptr, u32, bool)))
        .family(&HAVOK)
        .inputs(&[
            Input::Of(&[0, 1, 2, 255, 256]),
            Input::Of(&[0, 1, 0x80000000, u32::MAX]),
        ])
        .setup(|e, c| {
            let link = e.mem.alloc(4);
            e.mem.set_u32(link, 0xaaaa_5555);
            vec![link, c.word(1), c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn unlink_target() {
    Diff::new(entry!(0x0062_07a0,zone::unlink_target(Ptr,u32)->u32))
        .family(&HAVOK)
        .family(&LEAVES)
        .family(&engine_typed::ai::AI)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            let first = chain(e) + 4;
            let second = e.mem.u32(first + 4);
            let third = e.mem.alloc(16);
            e.mem.set_u32(second + 4, third);
            let link = [first, second, third, e.mem.alloc(16), first][c.word(0) as usize];
            vec![link, if c.word(0) == 4 { 0 } else { first }]
        })
        .run()
        .assert_same();
}

pub(super) fn removal_case(e: &mut Engine, scenario: u32) -> (u32, u32, u32) {
    let owner = e.mem.alloc(8);
    let first = chain(e);
    let second = e.mem.u32(first + 8) - 4;
    if scenario != 0 {
        e.mem.set_u32(owner + 4, first);
    }
    if scenario > 1 {
        let member = e.mem.alloc(32);
        e.mem.set_u32(first + 20, member);
    }
    e.register(0x0040_1030, |_, _| Ret::default());
    e.register(0x0087_e9b0, |_, _| Ret::default());
    e.register(0x006e_cd40, |e, a| {
        e.mem.set_u32(a[0] + 4, a[1]);
        Ret::default()
    });
    e.register_double(0x0057_b700, move |e, a| {
        if scenario == 3 {
            e.mem.set_u32(a[0] + 20, 0);
        }
        Ret::default()
    });
    (owner, first, second)
}

trait RemovalCases {
    fn removal_cases(self) -> Self;
}

impl RemovalCases for Diff {
    fn removal_cases(self) -> Self {
        self.family(&HAVOK)
            .family(&LEAVES)
            .family(&engine_typed::scene::SCENE)
            .goes_by_address(&[0x0040_1030, 0x0057_b700, 0x006e_cd40, 0x0087_e9b0])
            .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    }
}

#[test]
fn next_target() {
    Diff::new(entry!(0x0062_0180,zone::next_target(Ptr)->u32))
        .removal_cases()
        .setup(|e, c| {
            let n = c.word(0);
            let (_, first, second) = removal_case(e, n);
            vec![if n == 0 { second } else { first }]
        })
        .run()
        .assert_same();
}

#[test]
fn delete_zone_entry() {
    Diff::new(entry!(0x0062_0230,zone::delete_zone_entry(Ptr,u32)->Ptr))
        .removal_cases()
        .setup(|e, c| {
            let n = c.word(0);
            let (_, first, _) = removal_case(e, n);
            vec![first, n]
        })
        .run()
        .assert_same();
}

#[test]
fn discard_target() {
    Diff::new(entry!(0x0062_05e0, zone::discard_target(Ptr, u32)))
        .removal_cases()
        .setup(|e, c| {
            let n = c.word(0);
            let (owner, first, second) = removal_case(e, n);
            vec![
                owner,
                match n {
                    0 => 0,
                    1 => first,
                    _ => second,
                },
            ]
        })
        .run()
        .assert_same();
}

#[test]
fn detach_by_key() {
    Diff::new(entry!(0x0062_0680,zone::detach_by_key(Ptr,u32,u32)->u32))
        .removal_cases()
        .setup(|e, c| {
            let n = c.word(0);
            let (owner, _, _) = removal_case(e, n);
            vec![
                owner,
                if n == 4 {
                    99
                } else if n == 1 {
                    20
                } else {
                    10
                },
                77,
            ]
        })
        .run()
        .assert_same();
}

#[test]
fn detach_target() {
    Diff::new(entry!(0x0062_06d0, zone::detach_target(Ptr, Ptr, Ptr)))
        .removal_cases()
        .setup(|e, c| {
            let n = c.word(0);
            let (owner, first, _) = removal_case(e, n);
            vec![owner, first, if n == 0 { 0 } else { 77 }]
        })
        .run()
        .assert_same();
}

#[test]
fn material_index() {
    Diff::new(entry!(0x0062_05a0,zone::material_index(Ptr)->u32))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 31, 32, 63, 0xdead_beef, u32::MAX])])
        .setup(|e, c| {
            let shape = e.mem.alloc(20);
            e.mem.set_u32(shape + 16, c.word(0));
            vec![shape]
        })
        .run()
        .assert_same();
}

fn prepare_pair(e: &mut Engine, n: u32) -> Vec<u32> {
    let listener = e.mem.alloc(8);
    let pair = e.mem.alloc(80);
    let zone = e.mem.alloc(32);
    let item = e.mem.alloc(80);
    let owner = e.mem.alloc(20);
    let source = e.mem.alloc(4);
    let table = e.mem.alloc(228);
    for address in [zone, source, owner] {
        e.mem.set_u32(address, table);
    }
    e.mem.set_u32(table, 0x0130_0040);
    e.mem.set_u32(table + 204, 0x0130_0080);
    e.mem.set_u32(table + 224, 0x0130_00c0);
    e.mem.set_u32(owner + 16, 0x1234_5679);
    e.mem.set_u32(pair + 32, 100);
    e.mem.set_u32(pair + 72, 200);
    e.mem.set_u32(pair + 76, if n == 6 { u32::MAX } else { 77 });
    e.mem.set_u32(zone + 12, 345);
    e.register(0x004b_5820, |_, a| Ret {
        eax: a[0] + 1,
        ..Ret::default()
    });
    e.register(0x0056_f930, |_, a| Ret {
        eax: a[0] + 1,
        ..Ret::default()
    });
    e.register_double(0x0062_0260, move |_, _| Ret {
        eax: if n == 0 { 0 } else { zone },
        ..Ret::default()
    });
    for addr in [0x0130_0040, 0x0061_fd70] {
        e.register_double(addr, move |_, _| Ret {
            eax: if n == 1 { 0 } else { item },
            ..Ret::default()
        });
    }
    for addr in [
        0x0062_05c0,
        0x0053_8f40,
        0x004a_3f10,
        0x0087_ce80,
        0x0056_d300,
    ] {
        e.register(addr, |_, _| Ret::default());
    }
    for (addr, answer) in [
        (0x004b_59f0, if n == 2 { 0 } else { 123 }),
        (0x0056_0dc0, 888),
        (0x004b_5a80, if n == 3 { 0 } else { 222 }),
        (0x004a_e6a0, if n == 4 { 0 } else { owner }),
        (0x0130_0080, if n == 5 { 0 } else { source }),
        (0x0062_05a0, 25),
    ] {
        e.register_double(addr, move |_, _| Ret {
            eax: answer,
            ..Ret::default()
        });
    }
    e.register(0x0130_00c0, |_, a| Ret {
        eax: a[1] + 4,
        ..Ret::default()
    });
    let (a, b) = match n {
        7 => (202, 102),
        8 => (0, 999),
        _ => (102, 202),
    };
    vec![listener, pair, a, b, 55, n & 1]
}

#[test]
fn register_contact() {
    Diff::new(entry!(0x0062_0340,zone::register_contact(Ptr,Ptr,u32,u32,u32,bool)->u32))
        .family(&LEAVES)
        .goes_by_address(&[
            0x004b_5820,
            0x0056_f930,
            0x0062_0260,
            0x0061_fd70,
            0x0062_05c0,
            0x004b_59f0,
            0x0056_0dc0,
            0x004b_5a80,
            0x004a_e6a0,
            0x0062_05a0,
            0x0087_ce80,
            0x0053_8f40,
            0x0056_d300,
        ])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8])])
        .setup(|e, c| prepare_pair(e, c.word(0)))
        .goes_by_address(&[0x004a_3f10])
        .run()
        .assert_same();
}
