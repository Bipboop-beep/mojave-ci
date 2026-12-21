use super::{block, list, object, ret, set_slot, words};
use engine_core::{
    prelude::*,
    typed::diff::{Diff, Input},
};
use engine_typed::{
    crt::CRT,
    dispatch::{platform, DISPATCH},
    scene::SCENE,
};

const CALLBACK: u32 = 0x0300_1144;
const AWARDS: u32 = 0x011f_7178;
const DLC: u32 = 0x011f_7244;
const TABLE: u32 = 0x011a_ccb8;

fn storage(e: &mut Engine, fail: bool) {
    e.map(0x011f_7000, 0x2000);
    e.register_double(0x00aa_3e40, move |e, a| {
        if fail {
            return ret(0);
        }
        let p = e.mem.alloc(a[1]);
        e.mem.write(p, &vec![0x6b; a[1] as usize]);
        ret(p)
    });
    e.register(0x00aa_4060, |e, a| {
        e.mem.set_u32(a[1], 0xdead_fade);
        ret(0)
    });
    e.register(0x00ae_83e0, |e, a| {
        words(e, a[0], &[0, 0]);
        ret(0)
    });
    e.register(CALLBACK, |_, _| ret(0));
}

fn packages(e: &mut Engine, populated: bool) -> u32 {
    let p = e.mem.alloc(0x24);
    if populated {
        let first = block(e, 8, &[0x4455]);
        let last = block(e, 8, &[0x3344]);
        let links = list(e, &[0, last, 0]);
        words(e, p + 12, &[first, links, 0x1234, 0, 0x2567, 0]);
    }
    p
}

#[test]
fn singletons() {
    Diff::new(entry!(0x00af_22d0, platform::awards() -> u32))
        .family(&DISPATCH)
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, c| {
            storage(e, c.word(0) != 0);
            if c.word(1) != 0 {
                e.set_global(AWARDS, 0x3456_7890u32);
            }
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00af_2360, platform::start_awards() -> u32))
        .family(&DISPATCH)
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, c| {
            storage(e, c.word(0) != 0);
            if c.word(1) != 0 {
                e.set_global(AWARDS, 0x3456_7890u32);
            }
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00af_26c0, platform::dlc() -> u32))
        .family(&DISPATCH)
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, c| {
            storage(e, c.word(0) != 0);
            if c.word(1) != 0 {
                e.set_global(DLC, 0x3456_7890u32);
            }
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00af_2750, platform::start_dlc() -> u32))
        .family(&DISPATCH)
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, c| {
            storage(e, c.word(0) != 0);
            if c.word(1) != 0 {
                e.set_global(DLC, 0x3456_7890u32);
            }
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00af_2370, platform::stop_awards()))
        .family(&DISPATCH)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            storage(e, false);
            if c.word(0) != 0 {
                let p = list(e, &[5, 7]);
                e.set_global(AWARDS, p);
            }
            vec![]
        })
        .goes_by_address(&[0x00ae_83e0])
        .run()
        .assert_same();

    Diff::new(entry!(0x00af_2760, platform::stop_dlc()))
        .family(&DISPATCH)
        .family(&SCENE)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            storage(e, false);
            if c.word(0) != 0 {
                let p = packages(e, true);
                e.set_global(DLC, p);
            }
            vec![]
        })
        .goes_by_address(&[0x00ae_83e0])
        .run()
        .assert_same();

    Diff::new(entry!(0x00af_3470, platform::cache_drive() -> u32))
        .family(&DISPATCH)
        .goes_by_address(&[0x00ec_658f])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            storage(e, false);
            e.mem.write(0x011f_72f8, &[0x6b; 0xd50]);
            e.set_global(0x011f_7724, 0x4200 | c.word(0));
            e.register(0x00ec_658f, |_, _| ret(0));
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00af_34f0, platform::game_data() -> u32))
        .family(&DISPATCH)
        .goes_by_address(&[0x00ec_658f])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            storage(e, false);
            e.mem.write(0x011f_72f8, &[0x6b; 0xd50]);
            e.set_global(0x011f_7f78, 0x4200 | c.word(0));
            e.register(0x00ec_658f, |_, _| ret(0));
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00af_35e0, platform::strings() -> u32))
        .family(&DISPATCH)
        .goes_by_address(&[0x00ec_658f])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            storage(e, false);
            e.mem.write(0x011f_72f8, &[0x6b; 0xd50]);
            e.set_global(0x011f_7fa0, 0x4200 | c.word(0));
            e.register(0x00ec_658f, |_, _| ret(0));
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00af_37d0, platform::disc_boot() -> u32))
        .family(&DISPATCH)
        .goes_by_address(&[0x00ec_658f])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            storage(e, false);
            e.mem.write(0x011f_72f8, &[0x6b; 0xd50]);
            e.set_global(0x011f_7ff8, 0x4200 | c.word(0));
            e.register(0x00ec_658f, |_, _| ret(0));
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00af_3850, platform::system_info() -> u32))
        .family(&DISPATCH)
        .goes_by_address(&[0x00ec_658f])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            storage(e, false);
            e.mem.write(0x011f_72f8, &[0x6b; 0xd50]);
            e.set_global(0x011f_8048, 0x4200 | c.word(0));
            e.register(0x00ec_658f, |_, _| ret(0));
            vec![]
        })
        .run()
        .assert_same();
}
#[test]
fn award_queue() {
    Diff::new(entry!(0x00af_2420, platform::unlock(u32, u32) -> u8))
        .family(&DISPATCH)
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, c| {
            storage(e, c.word(0) != 0);
            vec![list(e, &[c.word(1)]), 0x8321]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00af_25b0, platform::add_tail(Ptr, u32)))
        .family(&DISPATCH)
        .inputs(&[Input::Flag, Input::Flag, Input::Flag])
        .setup(|e, c| {
            storage(e, c.word(0) != 0);
            vec![list(e, &[7, c.word(1)]), block(e, 4, &[c.word(2)])]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00af_2480, platform::submit_awards(u32)))
        .family(&DISPATCH)
        .inputs(&[Input::Of(&[0, 100, 101]), Input::Flag])
        .setup(|e, c| {
            storage(e, false);
            let stats = object(e, 4);
            set_slot(e, stats, 0x1c, CALLBACK);
            set_slot(e, stats, 0x28, CALLBACK + 4);
            e.register(CALLBACK + 4, |_, _| ret(0));
            let online = c.word(1) != 0;
            e.register_double(0x00fd_f490, move |_, _| ret(if online { stats } else { 0 }));
            e.register(0x0040_6d00, |e, a| {
                e.mem.set_u32(a[0], 0xfe00_0041 | a[3].wrapping_shl(8));
                ret(3)
            });
            let first = block(e, 4, &[c.word(0)]);
            let second = block(e, 4, &[u32::MAX]);
            let head = if c.word(0) == 0 {
                list(e, &[0])
            } else {
                list(e, &[first, second, 0])
            };
            // End the retry by changing the current item in the diagnostic callback.
            e.register_double(0x005b_5e40, move |e, _| {
                e.mem.set_u32(first, 9);
                ret(0)
            });
            vec![head]
        })
        .goes_by_address(&[0x00ae_83e0])
        .run()
        .assert_same();
}
#[test]
fn downloads() {
    Diff::new(entry!(0x00af_27c0, platform::init_dlc(u32) -> u32))
        .family(&DISPATCH)
        .setup(|e, _| vec![block(e, 36, &[0x1234_5678; 9])])
        .run()
        .assert_same();

    Diff::new(entry!(0x00af_2850, platform::destroy_dlc(u32)))
        .family(&DISPATCH)
        .family(&SCENE)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            storage(e, false);
            vec![packages(e, c.word(0) != 0)]
        })
        .goes_by_address(&[0x00ae_83e0])
        .run()
        .assert_same();

    Diff::new(entry!(0x00af_28f0, platform::open_store(u32, u32)))
        .family(&DISPATCH)
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, c| {
            let friends = object(e, 4);
            let utils = object(e, 4);
            set_slot(e, utils, 0x24, CALLBACK);
            set_slot(e, friends, 0x58, CALLBACK + 4);
            e.register(CALLBACK, |_, _| ret(123));
            e.register(CALLBACK + 4, |_, a| {
                assert_eq!(a[1], 123);
                ret(0)
            });
            for (addr, answer) in [
                (0x00fd_f474, friends * c.word(0)),
                (0x00fd_f49c, utils * c.word(1)),
            ] {
                e.register_double(addr, move |_, _| ret(answer));
            }
            vec![0x999, 0x555]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00af_2940, platform::scan_packages(Ptr, u32, u32) -> u32))
        .family(&DISPATCH)
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, c| {
            storage(e, c.word(0) != 0);
            e.map(TABLE, 32);
            words(e, TABLE, &[10, 0x98, 20, 0x78, 30, 0x56, u32::MAX]);
            let apps = object(e, 4);
            set_slot(e, apps, 0x1c, CALLBACK + 4);
            e.register(CALLBACK + 4, |_, a| {
                ret(if a[1] == 20 { 0x100 } else { 0x101 })
            });
            let answer = apps * c.word(1);
            e.register_double(0x00fd_f494, move |_, _| ret(answer));
            vec![packages(e, true), 4, 7]
        })
        .goes_by_address(&[0x00ae_83e0])
        .run()
        .assert_same();

    Diff::new(entry!(0x00af_2a60, platform::clear_packages(u32, u32)))
        .family(&DISPATCH)
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, c| {
            storage(e, false);
            vec![packages(e, c.word(0) != 0), 0x100 | c.word(1)]
        })
        .goes_by_address(&[0x00ae_83e0])
        .run()
        .assert_same();

    Diff::new(entry!(0x00af_2b10, platform::report_packages(Ptr, u32, u32) -> u32))
        .family(&DISPATCH)
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, c| {
            storage(e, false);
            vec![packages(e, c.word(0) != 0), 7, CALLBACK * c.word(1)]
        })
        .run()
        .assert_same();
}
#[test]
fn notifications() {
    Diff::new(entry!(0x00af_2db0, platform::update_network(u32)))
        .family(&DISPATCH)
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag, Input::Flag])
        .setup(|e, c| {
            storage(e, false);
            let user = object(e, 4);
            set_slot(e, user, 4, CALLBACK + 4);
            let stage = c.word(0);
            e.register_double(0x00fd_f498, move |_, _| ret(0x100 | u32::from(stage > 0)));
            e.register_double(0x00fd_f484, move |_, _| {
                ret(if stage > 1 { user } else { 0 })
            });
            e.register_double(CALLBACK + 4, move |_, _| ret(0x100 | u32::from(stage > 2)));
            vec![block(
                e,
                8,
                &[0xaaaa_0000 | c.word(1), CALLBACK * c.word(2)],
            )]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00af_3370, platform::change_state(u32, u32)))
        .family(&DISPATCH)
        .inputs(&[Input::Flag, Input::Of(&[7, 0x207, 0x281])])
        .setup(|e, c| {
            storage(e, false);
            let p = e.mem.alloc(0x98);
            e.mem.set_u32(p + 0x88, CALLBACK * c.word(0));
            e.mem.set_u8(p + 0x94, 7);
            vec![p, c.word(1)]
        })
        .run()
        .assert_same();
}
#[test]
fn utility_strings() {
    Diff::new(entry!(0x00af_2f80, platform::save_name(u32, u32) -> u8))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let p = e.mem.alloc(48);
            if c.word(0) != 0 {
                e.mem.write(p + 12, b"slot 7\0");
            }
            vec![p, e.mem.alloc(32)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00af_3570, platform::init_strings(u32) -> u32))
        .family(&DISPATCH)
        .setup(|e, _| vec![block(e, 36, &[0x9123_45ab; 9])])
        .run()
        .assert_same();

    Diff::new(entry!(0x00af_3680, platform::free_strings(u32)))
        .family(&DISPATCH)
        .setup(|e, _| {
            storage(e, false);
            let p = e.mem.alloc(36);
            for i in [1, 4, 8] {
                let s = e.mem.alloc(4);
                e.mem.set_u32(p + i * 4, s);
            }
            vec![p]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00af_36e0, platform::set_string(u32, u32, u32)))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, c| {
            storage(e, false);
            let p = e.mem.alloc(36);
            let source = block(e, 12, &[0x4544_4342, 0x46]);
            let old = block(e, 8, &[0x1111]);
            e.mem.set_u32(p + 32, old * c.word(0));
            vec![p, 7, source * c.word(1)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00af_3aa0, platform::start_disc_boot(u32, u32, u32) -> u32))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let boot = object(e, 0x50);
            set_slot(e, boot, 8, CALLBACK);
            e.register(CALLBACK, |_, _| ret(0));
            let src = block(e, 8, &[0x0062_6163]);
            vec![boot, src * c.word(0), 0x4433_2211]
        })
        .run()
        .assert_same();
}
fn system(e: &mut Engine) -> u32 {
    storage(e, false);
    let system = object(e, 0x98);
    e.mem.write(system + 4, &[0x6b; 0x94]);
    set_slot(e, system, 8, CALLBACK);
    for (guard, p) in [
        (0x011f_7724, 0x011f_72f8),
        (0x011f_7f78, 0x011f_7728),
        (0x011f_7fa0, 0x011f_7f7c),
        (0x011f_7ff8, 0x011f_7fa8),
        (0x011f_8048, 0x011f_8000),
    ] {
        e.mem.set_u32(guard, 1);
        let vt = block(e, 12, &[0, CALLBACK, CALLBACK]);
        e.mem.set_u32(p, vt);
    }
    let save = object(e, 8);
    set_slot(e, save, 4, CALLBACK);
    set_slot(e, save, 8, CALLBACK);
    let network = block(e, 8, &[1, CALLBACK]);
    e.register(0x00fd_f498, |_, _| ret(0));
    e.register_double(0x00af_2e50, move |_, _| ret(save));
    e.register_double(0x00af_2c90, move |_, _| ret(network));
    let awards = e.mem.alloc(8);
    e.set_global(AWARDS, awards);
    let store = packages(e, true);
    e.set_global(DLC, store);
    system
}
#[test]
fn utility_lifecycle() {
    Diff::new(entry!(0x00af_3140, platform::start_system(u32, u32, u32, u32) -> u32))
        .family(&DISPATCH)
        .goes_by_address(&[0x00af_2e50, 0x00af_2c90, 0x00ec_6130, 0x00ec_8d5f])
        .inputs(&[Input::Of(&[0, 6, 127, 132])])
        .setup(|e, c| {
            let p = system(e);
            let length = c.word(0);
            let src = e.mem.alloc(140);
            e.mem.write(src, &[0x61; 139]);
            e.register_double(0x00ec_6130, move |_, _| ret(length));
            e.register(0x00ec_8d5f, |e, a| {
                e.mem.set_u32(a[0], a[3]);
                ret(0)
            });
            vec![p, if length == 0 { 0 } else { src }, 0x6655, 0x8877]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00af_3250, platform::stop_system(u32)))
        .family(&DISPATCH)
        .family(&SCENE)
        .goes_by_address(&[0x00af_2e50, 0x00af_2c90, 0x00ec_61c0])
        .setup(|e, _| {
            let p = system(e);
            e.register(0x00ec_61c0, |e, a| {
                e.mem.write(a[0], &vec![0; a[2] as usize]);
                ret(a[0])
            });
            vec![p]
        })
        .goes_by_address(&[0x00ae_83e0])
        .run()
        .assert_same();

    Diff::new(entry!(0x00af_3340, platform::update_system(u32)))
        .family(&DISPATCH)
        .goes_by_address(&[0x00af_2c90])
        .setup(|e, _| vec![system(e)])
        .run()
        .assert_same();
}
