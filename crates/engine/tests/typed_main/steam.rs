use super::ret;
use engine_core::{
    entry,
    typed::diff::{Case, Diff, Input},
    Engine, Ptr,
};
use engine_typed::main_unit::{
    steam::{self, PackedPair, Steam, SteamCallback},
    MAIN,
};

fn setup_client(e: &mut Engine, c: &Case) -> u32 {
    let mode = c.word(0);
    let flag = c.word(1);
    e.map(0x011d_8000, 4096);
    let object = e.mem.alloc(0x44);
    for offset in [4, 0x18, 0x2c, 0x3c] {
        e.mem.set_u8(object + offset, flag as u8);
    }
    e.mem.set_u32(object + 0x40, 42);
    e.mem.set_u8(object + 0x3d, 0xaa);
    if mode == 7 {
        e.mem.set_u32(0x011d_8794, object);
    }
    let api = e.mem.alloc(4);
    let table = e.mem.alloc(0x28);
    e.mem.set_u32(api, table);
    for (offset, answer) in [
        (0, 1),
        (4, if mode >= 4 { 0x101 } else { 0x100 }),
        (0x24, 42),
    ] {
        let target = 0x0301_0000 + offset;
        e.mem.set_u32(table + offset, target);
        e.register_double(target, move |_, _| ret(answer));
    }
    for (slot, answer) in [
        (0x0040_1000, if mode == 0 { 0 } else { object }),
        (0x0040_1030, 0),
        (0x00fd_f478, if mode < 2 { 0x100 } else { 0x182 }),
        (0x00fd_f47c, 0),
        (0x00fd_f480, 0),
        (0x00fd_f484, if mode == 2 { 0 } else { api }),
        (0x00fd_f488, 0),
        (0x00fd_f48c, 0),
        (0x00fd_f490, if mode == 5 { 0 } else { api }),
        (0x00fd_f49c, if mode == 4 { 0 } else { api }),
    ] {
        e.register_double(slot, move |_, _| ret(answer));
    }
    object
}
fn setup_callback(e: &mut Engine, c: &Case) -> u32 {
    let cb = e.mem.alloc(0x14);
    e.mem.set_u32(cb + 4, 0xaabb_cc00 | c.word(0));
    e.mem.set_u32(cb + 8, 0x9123);
    e.mem.set_u32(cb + 12, 0x9876);
    e.mem.set_u32(cb + 16, 0x0301_0040);
    for slot in [0x00fd_f47c, 0x00fd_f48c, 0x0301_0040] {
        e.register_double(slot, |_, _| ret(0));
    }
    cb
}
trait SteamCases {
    fn client(self) -> Diff;
    fn callbacks(self) -> Diff;
}
impl SteamCases for Diff {
    fn client(self) -> Diff {
        self.family_with_doubles(&MAIN)
            .goes_by_address(&[0x0040_1000, 0x0040_1030])
            .inputs(&[
                Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]),
                Input::Of(&[0, 1, 0x82, 0xff]),
            ])
    }
    fn callbacks(self) -> Diff {
        self.family_with_doubles(&MAIN).inputs(&[
            Input::Of(&[0, 1, 2, 0xff]),
            Input::Of(&[0, 0x1234]),
            Input::Of(&[0, 0x5678]),
        ])
    }
}
#[test]
fn singleton_diff() {
    Diff::new(entry!(0x006f_f580,steam::singleton() -> Ptr<Steam>))
        .client()
        .setup(|e, c| {
            setup_client(e, c);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn initialized_diff() {
    Diff::new(entry!(0x006f_f610,steam::initialized() -> u8))
        .client()
        // A failed singleton allocation leaves both implementations reading null + 0x3c.
        .expect_stops(|c| c.word(0) == 0)
        .setup(|e, c| {
            setup_client(e, c);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn release_diff() {
    Diff::new(entry!(0x006f_f620, steam::release()))
        .client()
        .setup(|e, c| {
            setup_client(e, c);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn delete_diff() {
    Diff::new(entry!(
        0x006f_f660,
        steam::delete(Ptr<Steam>, u32) -> Ptr<Steam>
    ))
    .client()
    .setup(|e, c| {
        let object = setup_client(e, c);
        vec![object, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn construct_diff() {
    Diff::new(entry!(
        0x006f_f690,
        steam::construct(Ptr<Steam>) -> Ptr<Steam>
    ))
    .client()
    .setup(|e, c| {
        let object = setup_client(e, c);
        vec![object]
    })
    .run()
    .assert_same();
}

#[test]
fn destroy_diff() {
    Diff::new(entry!(0x006f_f7b0, steam::destroy(Ptr<Steam>)))
        .client()
        .setup(|e, c| {
            let object = setup_client(e, c);
            vec![object]
        })
        .run()
        .assert_same();
}

#[test]
fn logged_on_diff() {
    Diff::new(entry!(0x006f_f820, steam::logged_on(Ptr<Steam>) -> u8))
        .client()
        .setup(|e, c| {
            let object = setup_client(e, c);
            vec![object]
        })
        .run()
        .assert_same();
}

#[test]
fn pump_diff() {
    Diff::new(entry!(0x006f_f860, steam::pump(Ptr<Steam>)))
        .client()
        .setup(|e, c| {
            let object = setup_client(e, c);
            vec![object]
        })
        .run()
        .assert_same();
}

#[test]
fn set_flag_diff() {
    Diff::new(entry!(0x006f_f880, steam::set_flag(Ptr<Steam>, u8)))
        .client()
        .setup(|e, c| {
            let object = setup_client(e, c);
            vec![object, c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn stats_received_diff() {
    Diff::new(entry!(0x006f_f8a0, steam::stats_received(Ptr<Steam>, Ptr)))
        .client()
        .setup(|e, c| {
            let object = setup_client(e, c);
            let mode = c.word(0);
            let flag = c.word(1);
            let data = e.mem.alloc(12);
            e.mem.set_u32(data, if mode == 0 { 41 } else { 42 });
            e.mem.set_u32(data + 4, u32::from(mode == 1));
            e.mem.set_u32(data + 8, flag);
            vec![object, data]
        })
        .run()
        .assert_same();
}

#[test]
fn stored_diff() {
    Diff::new(entry!(0x006f_f8f0, steam::stored(Ptr<Steam>, Ptr)))
        .client()
        .setup(|e, c| {
            let object = setup_client(e, c);
            let mode = c.word(0);
            let flag = c.word(1);
            let data = e.mem.alloc(12);
            e.mem.set_u32(data, if mode == 0 { 41 } else { 42 });
            e.mem.set_u32(data + 4, u32::from(mode == 1));
            e.mem.set_u32(data + 8, flag);
            vec![object, data]
        })
        .run()
        .assert_same();
}

#[test]
fn construct_received_diff() {
    Diff::new(entry!(
        0x006f_f920,
        steam::construct_received(Ptr<SteamCallback>, u32, u32) -> Ptr<SteamCallback>
    ))
    .callbacks()
    .setup(|e, c| {
        let cb = setup_callback(e, c);
        vec![cb, c.word(1), c.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn construct_base_diff() {
    Diff::new(entry!(
        0x006f_f970,
        steam::construct_base(Ptr<SteamCallback>) -> Ptr<SteamCallback>
    ))
    .callbacks()
    .setup(|e, c| {
        let cb = setup_callback(e, c);
        vec![cb]
    })
    .run()
    .assert_same();
}

#[test]
fn destroy_received_diff() {
    Diff::new(entry!(
        0x006f_f9a0,
        steam::destroy_received(Ptr<SteamCallback>)
    ))
    .callbacks()
    .setup(|e, c| {
        let cb = setup_callback(e, c);
        vec![cb]
    })
    .run()
    .assert_same();
}

#[test]
fn dispatch_diff() {
    Diff::new(entry!(
        0x006f_f9d0,
        steam::dispatch(Ptr<SteamCallback>, u32)
    ))
    .callbacks()
    .setup(|e, c| {
        let cb = setup_callback(e, c);
        vec![cb, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn construct_stored_diff() {
    Diff::new(entry!(
        0x006f_f9f0,
        steam::construct_stored(Ptr<SteamCallback>, u32, u32) -> Ptr<SteamCallback>
    ))
    .callbacks()
    .setup(|e, c| {
        let cb = setup_callback(e, c);
        vec![cb, c.word(1), c.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn destroy_stored_diff() {
    Diff::new(entry!(
        0x006f_fa40,
        steam::destroy_stored(Ptr<SteamCallback>)
    ))
    .callbacks()
    .setup(|e, c| {
        let cb = setup_callback(e, c);
        vec![cb]
    })
    .run()
    .assert_same();
}

#[test]
fn construct_achievement_diff() {
    Diff::new(entry!(
        0x006f_fa70,
        steam::construct_achievement(Ptr<SteamCallback>, u32, u32) -> Ptr<SteamCallback>
    ))
    .callbacks()
    .setup(|e, c| {
        let cb = setup_callback(e, c);
        vec![cb, c.word(1), c.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn destroy_achievement_diff() {
    Diff::new(entry!(
        0x006f_fac0,
        steam::destroy_achievement(Ptr<SteamCallback>)
    ))
    .callbacks()
    .setup(|e, c| {
        let cb = setup_callback(e, c);
        vec![cb]
    })
    .run()
    .assert_same();
}

#[test]
fn dispatch_result_diff() {
    Diff::new(entry!(
        0x006f_faf0,
        steam::dispatch_result(Ptr<SteamCallback>, u32, u32, u32, u32)
    ))
    .callbacks()
    .setup(|e, c| {
        let cb = setup_callback(e, c);
        vec![cb, c.word(1), c.word(2), 4, 5]
    })
    .run()
    .assert_same();
}

#[test]
fn achievement_size_diff() {
    Diff::new(entry!(
        0x006f_fb10,
        steam::achievement_size(Ptr<SteamCallback>) -> u32
    ))
    .callbacks()
    .setup(|e, c| {
        let cb = setup_callback(e, c);
        vec![cb]
    })
    .run()
    .assert_same();
}

#[test]
fn register_received_diff() {
    Diff::new(entry!(
        0x006f_fb20,
        steam::register_received(Ptr<SteamCallback>, u32, u32)
    ))
    .callbacks()
    .setup(|e, c| {
        let cb = setup_callback(e, c);
        vec![cb, c.word(1), c.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn register_stored_diff() {
    Diff::new(entry!(
        0x006f_fb90,
        steam::register_stored(Ptr<SteamCallback>, u32, u32)
    ))
    .callbacks()
    .setup(|e, c| {
        let cb = setup_callback(e, c);
        vec![cb, c.word(1), c.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn unregister_diff() {
    Diff::new(entry!(0x006f_fc00, steam::unregister(Ptr<SteamCallback>)))
        .callbacks()
        .setup(|e, c| {
            let cb = setup_callback(e, c);
            vec![cb]
        })
        .run()
        .assert_same();
}

#[test]
fn register_achievement_diff() {
    Diff::new(entry!(
        0x006f_fc20,
        steam::register_achievement(Ptr<SteamCallback>, u32, u32)
    ))
    .callbacks()
    .setup(|e, c| {
        let cb = setup_callback(e, c);
        vec![cb, c.word(1), c.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn clear_pair_diff() {
    Diff::new(entry!(
        0x006f_fc90,
        steam::clear_pair(Ptr<PackedPair>) -> Ptr<PackedPair>
    ))
    .family(&MAIN)
    .inputs(&[
        Input::Of(&[0, u32::MAX, 0xabc0_1234]),
        Input::Of(&[0, 0x101, 0xff]),
        Input::Of(&[0, 0xf, 0x12]),
    ])
    .setup(|e, c| {
        let pair = e.mem.alloc(8);
        e.mem.set_u32(pair, 123);
        e.mem.set_u32(pair + 4, !c.word(0));
        vec![pair]
    })
    .run()
    .assert_same();
}

#[test]
fn construct_pair_diff() {
    Diff::new(entry!(
        0x006f_fcf0,
        steam::construct_pair(Ptr<PackedPair>, u32, u32, u32, u32) -> Ptr<PackedPair>
    ))
    .family(&MAIN)
    .inputs(&[
        Input::Of(&[0, u32::MAX, 0xabc0_1234]),
        Input::Of(&[0, 0x101, 0xff]),
        Input::Of(&[0, 0xf, 0x12]),
    ])
    .setup(|e, c| {
        let pair = e.mem.alloc(8);
        e.mem.set_u32(pair, 123);
        e.mem.set_u32(pair + 4, !c.word(0));
        vec![pair, 0x1234_5678, c.word(0), c.word(1), c.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn set_pair_diff() {
    Diff::new(entry!(
        0x006f_fd20,
        steam::set_pair(Ptr<PackedPair>, u32, u32, u32, u32)
    ))
    .family(&MAIN)
    .inputs(&[
        Input::Of(&[0, u32::MAX, 0xabc0_1234]),
        Input::Of(&[0, 0x101, 0xff]),
        Input::Of(&[0, 0xf, 0x12]),
    ])
    .setup(|e, c| {
        let pair = e.mem.alloc(8);
        e.mem.set_u32(pair, 123);
        e.mem.set_u32(pair + 4, !c.word(0));
        vec![pair, 0x1234_5678, c.word(0), c.word(1), c.word(2)]
    })
    .run()
    .assert_same();
}
