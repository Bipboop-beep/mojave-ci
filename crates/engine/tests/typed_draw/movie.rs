#[path = "../gamebryo/crt_thread.rs"]
mod crt_thread;
#[path = "../speedtree/printf_fixture.rs"]
mod printf_fixture;

use super::{obj, ret, set, vtable};
use engine_core::{
    prelude::*,
    typed::diff::{Diff, Input},
};
use engine_typed::{
    crt, dispatch,
    draw::{movie, DRAW},
};
const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
const SETTINGS: u32 = 0x0126_fac4;
const STUB: u32 = 0x0310_0100;

fn reply(e: &mut Engine, addr: u32, value: u32) {
    e.register_double(addr, move |_, _| ret(value));
}
fn movie_heap(e: &mut Engine, fail: bool) {
    e.register_double(0x00aa_3e40, move |e, a| {
        if fail {
            return ret(0);
        }
        let block = e.mem.alloc(a[1]);
        e.mem.write(block, &vec![0x6b; a[1] as usize]);
        ret(block)
    });
    e.register(0x00aa_4060, |e, a| {
        e.mem.set_u32(a[1], 0xfdfe_1122);
        ret(0)
    });
    let tls = e.tls();
    set(e, tls + 0x2b4, 0x1234);
    reply(e, 0x005b_5e40, 0);
}
fn allocate(e: &mut Engine, fail: bool) {
    movie_heap(e, fail);
    e.register(0x00ec_1f20, |e, a| {
        e.mem.write(a[0], &[0; 40]);
        ret(a[0])
    });
    for addr in [0x00ec_1f40, 0x00ec_1fb0, 0x00ec_1fd0] {
        reply(e, addr, 0);
    }
}
fn open_movie_env(e: &mut Engine, opened_handle: u32) -> u32 {
    for page in [0x010f_1000u32, 0x0126_f000] {
        if !e.mem.is_mapped(page) {
            e.map(page, 0x1000);
        }
    }
    e.mem.write(0x010f_1ba8, b"Data\\Video\\\0");
    e.mem.write(0x010f_1b88, b"Failed %s\0");
    e.register_double(0x00fd_f1d0, |_, _| ret(42)); // GetCurrentThreadId
    e.register_double(0x00fd_f3b8, move |_, _| ret(opened_handle)); // BinkOpen
    let mgr_vt = vtable(
        e,
        &[
            (0x14, STUB + 0x30),
            (0x18, STUB + 0x34),
            (0x3c, STUB + 0x38),
        ],
    );
    reply(e, STUB + 0x30, 0);
    reply(e, STUB + 0x34, 0);
    reply(e, STUB + 0x38, 42);
    let mgr = obj(e, 0x54, mgr_vt);
    let map_vt = vtable(e, &[(4, STUB + 0x40)]);
    reply(e, STUB + 0x40, 0);
    set(e, mgr + 0x40, map_vt);
    set(e, mgr + 0x44, 1);
    let buckets = e.mem.alloc(4);
    set(e, mgr + 0x48, buckets);
    reply(e, STUB + 0x44, 0);
    set(e, mgr + 0x1c, STUB + 0x44);
    set(e, SETTINGS, mgr);
    let name = e.mem.alloc(0x10);
    e.mem.write(name, b"intro.bik\0");
    name
}
fn names(e: &mut Engine, owner: bool) -> u32 {
    allocate(e, false);
    let player = e.mem.alloc(0x54);
    let map = player + 0x40;
    let table = vtable(e, &[(4, STUB), (8, STUB + 4), (12, STUB + 8)]);
    set(e, map, table);
    reply(e, STUB, 1);
    e.register(STUB + 4, |_, a| ret(u32::from(a[1] == a[2])));
    e.register(STUB + 8, |e, a| {
        set(e, a[1] + 4, a[2]);
        set(e, a[1] + 8, a[3]);
        ret(0)
    });
    let buckets = e.mem.alloc(12);
    set(e, map + 4, 3);
    set(e, map + 8, buckets);
    set(e, map + 12, 2);
    e.mem.set_u8(map + 16, u8::from(owner));
    for key in [0x7777, 0x8888] {
        let item = e.mem.alloc(12);
        let value = e.mem.alloc(12);
        let prev = e.mem.u32(buckets + 4);
        set(e, item, prev);
        set(e, item + 4, key);
        set(e, item + 8, value);
        set(e, buckets + 4, item);
    }
    e.register(0x006b_7f20, |e, a| {
        let item = e.mem.u32(a[1]);
        let next = e.mem.u32(item);
        let key = e.mem.u32(item + 4);
        let value = e.mem.u32(item + 8);
        set(e, a[1], next);
        set(e, a[2], key);
        set(e, a[3], value);
        ret(0)
    });
    e.register(0x0043_8af0, |e, a| {
        let slots = e.mem.u32(a[0] + 8);
        set(e, slots + 4, 0);
        set(e, a[0] + 12, 0);
        ret(0)
    });
    reply(e, 0x00aa_10f0, 0);
    player
}
fn text(e: &mut Engine, s: &[u8]) -> u32 {
    let p = e.mem.alloc(64);
    e.mem.write(p, s);
    p
}

#[test]
fn file_maps() {
    Diff::new(entry!(0x00ec_1a90, movie::destroy_strings(Ptr)))
        .family(&DRAW)
        .goes_by_address(&[0x0043_8af0, 0x00aa_10f0])
        .inputs(&[Input::Flag])
        .setup(|e, c| vec![names(e, c.word(0) != 0) + 64])
        .run()
        .assert_same();

    Diff::new(entry!(0x00ec_1b80, movie::destroy_root(Ptr)))
        .family(&DRAW)
        .goes_by_address(&[0x0043_8af0, 0x00aa_10f0])
        .inputs(&[Input::Flag])
        .setup(|e, c| vec![names(e, c.word(0) != 0) + 64])
        .run()
        .assert_same();

    Diff::new(entry!(0x00ec_1bb0, movie::destroy_map(Ptr)))
        .family(&DRAW)
        .goes_by_address(&[0x0043_8af0, 0x00aa_10f0])
        .inputs(&[Input::Flag])
        .setup(|e, c| vec![names(e, c.word(0) != 0) + 64])
        .run()
        .assert_same();

    Diff::new(entry!(0x00ec_1d30, movie::destroy_name_map(Ptr)))
        .family(&DRAW)
        .goes_by_address(&[0x0043_8af0, 0x00aa_10f0])
        .inputs(&[Input::Flag])
        .setup(|e, c| vec![names(e, c.word(0) != 0) + 64])
        .run()
        .assert_same();

    Diff::new(entry!(0x00ec_1df0, movie::delete_root(Ptr, u32) -> Ptr))
        .family(&DRAW)
        .goes_by_address(&[0x0043_8af0, 0x00aa_10f0])
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, c| vec![names(e, c.word(0) != 0) + 64, 2 | c.word(1)])
        .run()
        .assert_same();

    Diff::new(entry!(0x00ec_1e40, movie::delete_map(Ptr, u32) -> Ptr))
        .family(&DRAW)
        .goes_by_address(&[0x0043_8af0, 0x00aa_10f0])
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, c| vec![names(e, c.word(0) != 0) + 64, 2 | c.word(1)])
        .run()
        .assert_same();

    Diff::new(entry!(0x00ec_1ee0, movie::delete_names(Ptr, u32) -> Ptr))
        .family(&DRAW)
        .goes_by_address(&[0x0043_8af0, 0x00aa_10f0])
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, c| vec![names(e, c.word(0) != 0) + 64, 2 | c.word(1)])
        .run()
        .assert_same();

    Diff::new(entry!(0x00ec_2e50, movie::free_paths(Ptr)))
        .family(&DRAW)
        .goes_by_address(&[0x0043_8af0, 0x006b_7f20])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let p = names(e, true);
            if c.word(0) == 0 {
                set(e, p + 68, 0);
            }
            vec![p]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00ec_2f00, movie::set_path(Ptr, u32, u32)))
        .family(&DRAW)
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, c| {
            vec![
                names(e, c.word(0) != 0) + 64,
                if c.word(1) == 0 { 0x7777 } else { 0x1234 },
                0x3456,
            ]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00ec_15e0, movie::destroy_player(Ptr)))
        .family(&DRAW)
        .goes_by_address(&[
            0x0043_8af0,
            0x006b_7f20,
            0x00aa_10f0,
            0x00ec_1f40,
            0x00ec_1fd0,
        ])
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, c| {
            let p = names(e, true);
            let active = e.mem.alloc(40);
            let paused = e.mem.alloc(40);
            set(e, p + 12, active * c.word(0));
            set(e, p + 16, paused * c.word(1));
            set(e, p + 0x34, 0x45);
            reply(e, 0x00fd_f07c, 1);
            vec![p]
        })
        .run()
        .assert_same();
}
#[test]
fn file_names() {
    Diff::new(entry!(0x00ec_1c30, movie::hash(Ptr, u32) -> u32))
        .family(&DRAW)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let map = e.mem.alloc(20);
            set(e, map + 4, 37);
            let key = text(e, if c.word(0) == 0 { b"" } else { b"FoL\x83Name" });
            vec![map, key]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00ec_1d50, movie::hash_folded(Ptr, u32) -> u32))
        .family(&DRAW)
        .goes_by_address(&[0x00ec_67aa])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let map = e.mem.alloc(20);
            set(e, map + 4, 37);
            let key = text(e, if c.word(0) == 0 { b"" } else { b"FoL\x83Name" });
            e.register(0x00ec_67aa, |_, a| ret(a[0] | 32));
            vec![map, key]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00ec_1dc0, movie::same_name(Ptr, u32, u32) -> bool))
        .family(&DRAW)
        .goes_by_address(&[0x00ec_68e4])
        .inputs(&[Input::Of(&[0, 256])])
        .setup(|e, c| {
            reply(e, 0x00ec_68e4, c.word(0));
            vec![0x23, text(e, b"Name"), text(e, b"name")]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00ec_1cc0, movie::store_value(Ptr, u32, u32, u32)))
        .family(&DRAW)
        .family(&engine_typed::crt::CRT)
        .goes_by_address(&[0x00aa_1070])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let p = names(e, c.word(0) != 0);
            e.register(0x00aa_1070, |e, a| ret(e.mem.alloc(a[0])));
            vec![p + 64, e.mem.alloc(12), text(e, b"intro"), 0x1234]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00ec_2d80, movie::add_path(Ptr, u32, u32)))
        .family(&DRAW)
        .family(&engine_typed::crt::CRT)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            vec![
                names(e, true),
                if c.word(0) == 0 { 0x7777 } else { 0x5555 },
                text(e, b"intro.bik"),
            ]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00ec_2df0, movie::find_path(Ptr, u32, u32) -> bool))
        .family(&DRAW)
        .family(&engine_typed::crt::CRT)
        .goes_by_address(&[0x0085_3130])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let p = names(e, false);
            let path = text(e, b"intro.bik");
            let found = c.word(0);
            e.register_double(0x0085_3130, move |e, a| {
                if found != 0 {
                    set(e, a[2], path);
                }
                ret(found)
            });
            vec![p, 0x137, e.mem.alloc(260)]
        })
        .run()
        .assert_same();
}
fn thread(e: &mut Engine) -> u32 {
    e.map(0x0126_f000, 0x1000);
    set(e, 0x0126_fae4, 3);
    let p = e.mem.alloc(0x54);
    set(e, p + 4, 0x85);
    set(e, p + 8, 0x67);
    set(e, p + 0x34, 0x55);
    set(e, p + 0x30, 2);
    e.register(0x00fd_f124, |e, a| {
        set(e, a[5], 123);
        ret(0x451)
    });
    for addr in [0x00aa_2740, 0x00fd_f11c, 0x00fd_f158, 0x00fd_f1c8, STUB] {
        reply(e, addr, 0x53);
    }
    e.register(0x00fd_f1c4, |e, a| {
        let count = e.mem.u32(a[0]).wrapping_sub(1);
        set(e, a[0], count);
        ret(count)
    });
    set(e, p + 0x1c, STUB);
    set(e, SETTINGS, p);
    p
}
#[test]
fn sequence_threads() {
    Diff::new(entry!(0x00ec_16d0, movie::start_sequence(Ptr, u32, u8, u32, u8, u8, f32) -> u32))
        .family(&DRAW)
        .goes_by_address(&[0x00aa_2740])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[
            Input::Of(&[u32::MAX, 1]),
            Input::Of(&[0x3f80_0001, 0x7f80_0001]),
        ])
        .setup(|e, c| vec![thread(e), 0x72, 7, c.word(0), 8, 9, c.word(1)])
        .run()
        .assert_same();

    Diff::new(entry!(0x00ec_1940, movie::start_loader(Ptr, u32, u32) -> u32))
        .family(&DRAW)
        .goes_by_address(&[0x00aa_2740])
        .setup(|e, _| vec![thread(e), 0x5544, STUB + 8])
        .run()
        .assert_same();

    Diff::new(entry!(0x00ec_19a0, movie::wait_for_loader(Ptr)))
        .family(&DRAW)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let p = thread(e);
            set(e, p + 4, c.word(0));
            vec![p]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00ec_18a0, movie::set_priority(Ptr, u32) -> u32))
        .family(&DRAW)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, u32::MAX])])
        .setup(|e, c| vec![thread(e), c.word(0)])
        .run()
        .assert_same();

    Diff::new(entry!(0x00ec_2c10, movie::raise_priority(Ptr)))
        .family(&DRAW)
        .inputs(&[Input::Of(&[u32::MAX, 3, 4, 5])])
        .setup(|e, c| {
            let p = thread(e);
            set(e, p + 0x2c, c.word(0));
            vec![p]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00ec_2c40, movie::lower_priority(Ptr)))
        .family(&DRAW)
        .inputs(&[Input::Of(&[u32::MAX, 3, 4, 5])])
        .setup(|e, c| {
            let p = thread(e);
            set(e, p + 0x2c, c.word(0));
            vec![p]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00ec_17c0, movie::sequence_active(Ptr) -> bool))
        .family(&DRAW)
        .inputs(&[Input::Flag, Input::Of(&[0x103, 0x104])])
        .setup(|e, c| {
            let p = thread(e);
            set(e, p + 8, c.word(0));
            let code = c.word(1);
            e.register_double(0x00fd_f168, move |e, a| {
                set(e, a[1], code);
                ret(1)
            });
            vec![p]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00ec_1840, movie::continue_playing(Ptr, u32) -> bool))
        .family(&DRAW)
        .inputs(&[Input::Of(&[0, 2])])
        .setup(|e, c| {
            let p = thread(e);
            let pending = e.mem.alloc(4);
            set(e, pending, c.word(0));
            e.register_double(0x00fd_f29c, move |e, a| {
                let n = e.mem.u32(pending);
                set(e, pending, n.saturating_sub(1));
                set(e, a[0], n);
                ret(n)
            });
            reply(e, 0x00fd_f298, 1);
            e.register_double(0x00fd_f294, move |e, _| {
                e.mem.set_u8(p + 0x21, 1);
                ret(0)
            });
            vec![p, 42]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00ec_29b0, movie::stop_sequence(Ptr)))
        .family(&DRAW)
        .setup(|e, _| vec![thread(e)])
        .run()
        .assert_same();

    Diff::new(entry!(0x00ec_29d0, movie::wait_until_ready(Ptr)))
        .family(&DRAW)
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, c| {
            let p = thread(e);
            let m = e.mem.alloc(40);
            set(e, p + 12, m * c.word(0));
            e.mem.set_u8(m + 36, c.word(1).to_le_bytes()[0]);
            e.register_double(0x00fd_f104, move |e, _| {
                set(e, p + 8, 0);
                ret(0)
            });
            vec![p]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00ec_2d40, movie::publish_movie(Ptr, u32)))
        .family(&DRAW)
        .setup(|e, _| vec![thread(e), 0x7834])
        .run()
        .assert_same();
}
fn player(e: &mut Engine, sound: u32) -> u32 {
    e.map(0x00fd_f000, 0x1000);
    set(e, 0x00fd_f3b4, 0x3456);
    reply(e, 0x00fd_f3a0, 0);
    reply(e, 0x00fd_f0b4, 0x4545);
    let audio = e.mem.alloc(8);
    set(e, audio + 4, sound);
    reply(e, 0x0045_3a70, audio);
    e.register(0x004f_1540, |e, a| ret(e.mem.u32(a[0] + 4)));
    e.register(0x00ec_3020, |e, a| {
        set(e, a[0] + 4, a[1]);
        ret(a[0])
    });
    let p = e.mem.alloc(0x54);
    e.mem.write(p, &[0x6b; 0x54]);
    p
}
#[test]
fn player_lifetime() {
    Diff::new(entry!(0x00ec_20c0, movie::construct_player(Ptr) -> Ptr))
        .family(&DRAW)
        .goes_by_address(&[0x00ec_3020])
        .setup(|e, _| vec![player(e, 1)])
        .run()
        .assert_same();

    Diff::new(entry!(0x0086_70e0, movie::construct_game_player(Ptr) -> Ptr))
        .family(&DRAW)
        .goes_by_address(&[0x0045_3a70, 0x004f_1540, 0x00ec_3020])
        .inputs(&[Input::Flag])
        .setup(|e, c| vec![player(e, c.word(0))])
        .run()
        .assert_same();

    Diff::new(entry!(0x00ec_1680, movie::set_sound(Ptr, u8)))
        .family(&DRAW)
        .inputs(&[Input::Flag])
        .setup(|e, c| vec![player(e, 0), c.word(0)])
        .run()
        .assert_same();

    Diff::new(entry!(0x00ec_1ff0, movie::allocate_movie(u32) -> u32))
        .family(&DRAW)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            allocate(e, c.word(0) != 0);
            vec![16]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00ec_2a10, movie::pause(Ptr)))
        .family(&DRAW)
        .goes_by_address(&[0x00ec_1fb0])
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, c| {
            allocate(e, false);
            let p = e.mem.alloc(0x54);
            let m = e.mem.alloc(40);
            set(e, p + 12, m * c.word(0));
            set(e, p + 16, c.word(1) * 0x1234);
            vec![p]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00ec_2a60, movie::resume(Ptr)))
        .family(&DRAW)
        .goes_by_address(&[0x00ec_1fd0])
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, c| {
            allocate(e, false);
            let p = e.mem.alloc(0x54);
            let m = e.mem.alloc(40);
            set(e, p + 12, m * c.word(0));
            set(e, p + 16, c.word(1) * 0x1234);
            vec![p]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00ec_25e0, movie::stop(Ptr)))
        .family(&DRAW)
        .goes_by_address(&[0x00ec_1f40, 0x00ec_1fd0])
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, c| {
            allocate(e, false);
            let p = e.mem.alloc(0x54);
            let m = e.mem.alloc(40);
            set(e, p + 12, m * c.word(0));
            set(e, p + 16, c.word(1) * 0x1234);
            vec![p]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00ec_1f60, movie::open_stream(Ptr, u32, u32) -> bool))
        .family(&DRAW)
        .goes_by_address(&[0x00ec_0cd0])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            reply(e, 0x00ec_0cd0, c.word(0));
            vec![e.mem.alloc(40), 0x33, 0x182]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00ec_2490, movie::open(Ptr, u32, u32) -> bool))
        .family(&DRAW)
        .goes_by_address(&[
            0x00ec_0cd0,
            0x00ec_1f20,
            0x00ec_1f40,
            0x00ec_1fb0,
            0x00ec_1fd0,
        ])
        .inputs(&[Input::Flag, Input::Flag, Input::Flag])
        .setup(|e, c| {
            allocate(e, false);
            let p = e.mem.alloc(0x54);
            let active = e.mem.alloc(40);
            let saved = e.mem.alloc(40);
            set(e, p + 12, active);
            set(e, p + 20, c.word(0) * saved);
            e.mem.set_u8(p + 24, c.word(1).to_le_bytes()[0]);
            reply(e, 0x00ec_0cd0, c.word(2));
            vec![p, 0x344, 0x181]
        })
        .run()
        .assert_same();
}

fn dimensions(e: &mut Engine) -> u32 {
    e.map(0x0101_1590, 8);
    e.mem.set_u64(0x0101_1590, 2.0f64.to_bits());
    let vt = vtable(e, &[(0x28, STUB), (0x2c, STUB + 4), (0x34, STUB + 8)]);
    reply(e, STUB, 1921);
    reply(e, STUB + 4, 1081);
    reply(e, STUB + 8, 7);
    obj(e, 4, vt)
}
#[test]
fn display_size() {
    Diff::new(entry!(0x00ec_2aa0, movie::scale(Ptr, u32, u32, u32) -> f64))
        .family(&DRAW)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[
            Input::Of(&[1283, 0, 0x8000_0001]),
            Input::Of(&[0x100, 0x101]),
        ])
        .setup(|e, c| vec![dimensions(e), c.word(0), 719, c.word(1)])
        .run()
        .assert_same();

    Diff::new(entry!(0x00ec_2b20, movie::offset_x(Ptr, u32, u32, u32) -> f64))
        .family(&DRAW)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[
            Input::Of(&[0x3fc0_0001, 0xbf00_0001]),
            Input::Of(&[0x100, 0x101]),
        ])
        .setup(|e, c| vec![dimensions(e), c.word(0), 1281, c.word(1)])
        .run()
        .assert_same();

    Diff::new(entry!(0x00ec_2bb0, movie::offset_y(Ptr, u32, u32, u32) -> f64))
        .family(&DRAW)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[
            Input::Of(&[0x3fc0_0001, 0xbf00_0001]),
            Input::Of(&[0x100, 0x101]),
        ])
        .setup(|e, c| vec![dimensions(e), c.word(0), 1281, c.word(1)])
        .run()
        .assert_same();
}
fn tiles(e: &mut Engine, edges: u32, fail: bool) -> u32 {
    if !e.mem.is_mapped(0x011f_4000) {
        e.map(0x011f_4000, 0x1000);
    }
    let vt = vtable(
        e,
        &[
            (8, STUB),
            (0x4c, STUB + 4),
            (0x50, STUB + 8),
            (0x7c, STUB + 12),
            (0x8c, STUB + 12),
            (0x94, STUB + 12),
            (0xe4, STUB + 12),
            (0x104, STUB + 16),
            (0x14c, STUB + 16),
            (0x15c, STUB + 16),
            (0x160, STUB + 16),
            (0x164, STUB + 16),
        ],
    );
    for target in [
        STUB,
        STUB + 8,
        STUB + 12,
        STUB + 16,
        0x00ec_0460,
        0x00fd_f3bc,
        0x00fd_f3c0,
    ] {
        reply(e, target, 0);
    }
    let state = obj(e, 0x10, vt);
    let holder = e.mem.alloc(0x900);
    set(e, holder + 0x8b8, state);
    set(e, 0x011f_4748, holder);
    e.register_double(STUB + 4, move |e, a| {
        if fail {
            return ret(0x8000_0001);
        }
        set(e, a[2], 384);
        set(e, a[2] + 4, a[0] + 4);
        ret(0)
    });
    let device = obj(e, 4, vt);
    let grid = e.mem.alloc(0x44);
    set(e, grid, device);
    let slots = e.mem.alloc(36);
    for i in 0..9 {
        let handle = obj(e, 8, vt);
        set(e, slots + i * 4, handle);
    }
    set(e, grid + 0x20, 9);
    set(e, grid + 0x24, 2);
    set(e, grid + 0x28, 2);
    set(e, grid + 0x2c, 13 * (edges & 1));
    set(e, grid + 0x30, 17 * (edges >> 1));
    set(e, grid + 0x3c, 64);
    set(e, grid + 0x40, slots);
    grid
}
#[test]
fn texture_grid() {
    Diff::new(entry!(0x00eb_fd20, movie::release_textures(Ptr)))
        .family(&DRAW)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            allocate(e, false);
            let grid = tiles(e, 3, false);
            let slots = e.mem.u32(grid + 64);
            set(e, slots + 4, 0);
            set(e, grid + 64, slots * c.word(0));
            vec![grid]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00eb_fda0, movie::lock_tile(Ptr, u32, u32, u32, u32, u32, u32) -> u32))
        .family(&DRAW)
        .inputs(&[
            Input::Of(&[3, 0]),
            Input::Flag,
            Input::Of(&[0, 8, 9]),
            Input::Flag,
        ])
        .setup(|e, c| {
            let grid = tiles(e, c.word(0), c.word(1) != 0);
            set(e, grid + 20, c.word(2));
            let output = e.mem.alloc(24);
            let mut args = vec![grid];
            for i in 0..6 {
                args.push(if c.word(3) == 0 { 0 } else { output + 4 * i });
            }
            args
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00eb_ff00, movie::unlock_tile(Ptr) -> u32))
        .family(&DRAW)
        .setup(|e, _| {
            let grid = tiles(e, 3, false);
            set(e, grid + 20, 3);
            vec![grid]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00eb_ff30,
        movie::draw_tiles(Ptr, f32, f32, f32, f32)
    ))
    .family(&DRAW)
    .goes_by_address(&[0x00ec_0460])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        vec![
            tiles(e, c.word(0), false),
            0xbf01_0001,
            0x3f04_2384,
            0x3f80_10f1,
            0x3e11_aa32,
        ]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00ec_14d0, movie::copy_frame(u32, u32, u32) -> bool))
        .family(&DRAW)
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, c| {
            let grid = tiles(e, 3, c.word(0) != 0);
            let bink = e.mem.alloc(12);
            set(e, bink + 4, 718);
            e.register(0x00fd_f3c0, |_, a| {
                ret(u32::from(a[6] == 128 && a[7] == 128))
            });
            vec![bink, grid, c.word(1)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00ec_1570, movie::reset(Ptr)))
        .family(&DRAW)
        .setup(|e, _| {
            let m = e.mem.alloc(40);
            e.mem.write(m, &[0x6b; 40]);
            vec![m]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00ec_1020, movie::close(Ptr)))
        .family(&DRAW)
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, c| {
            allocate(e, false);
            let grid = tiles(e, 3, false);
            let m = e.mem.alloc(40);
            set(e, m, 0x25 * c.word(0));
            set(e, m + 8, grid * c.word(1));
            reply(e, 0x00fd_f3a4, 0);
            vec![m]
        })
        .run()
        .assert_same();
}
fn playback(e: &mut Engine, stage: u32) -> (u32, u32) {
    allocate(e, false);
    for page in [
        0x0126_f000,
        0x011f_9000,
        0x011f_4000,
        0x011a_d000,
        0x0101_2000,
        0x0101_7000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_u64(0x0101_7b70, 1000.0f64.to_bits());
    e.mem.set_u64(0x0101_2060, 0);
    for (addr, value) in [
        (0x011a_d840, 0.127f32),
        (0x011a_d844, 0.932),
        (0x011a_d848, 0.897),
        (0x011a_d84c, 0.051),
    ] {
        e.mem.set_f32(addr, value);
    }
    e.mem.set_u8(0x011f_9426, u8::from(stage != 3));
    let grid = tiles(e, 3, false);
    let bink = e.mem.alloc(12);
    set(e, bink + 4, 719);
    set(e, bink + 8, 2);
    let vt = vtable(
        e,
        &[
            (0xac, STUB + 32),
            (0xbc, STUB + 36),
            (0xa4, STUB + 40),
            (0xa8, STUB + 44),
            (0x44, STUB + 48),
            (0x94, STUB + 52),
        ],
    );
    let device = obj(e, 4, vt);
    let vt = vtable(
        e,
        &[
            (4, STUB + 56),
            (8, STUB + 60),
            (12, STUB + 64),
            (16, STUB + 68),
            (0x30, STUB + 72),
            (0x40, STUB + 76),
            (0x20, STUB + 80),
            (0x24, STUB + 84),
            (0x3c, STUB + 88),
        ],
    );
    let p = obj(e, 0x54, vt);
    set(e, SETTINGS, p);
    e.mem.set_u8(p + 25, u8::from(stage == 4));
    for i in (32..=88).step_by(4) {
        reply(e, STUB + i, 0);
    }
    reply(e, STUB + 72, u32::from(stage == 3));
    reply(e, STUB + 88, 7);
    let calls = e.mem.alloc(4);
    e.register_double(STUB + 76, move |e, _| {
        let count = e.mem.u32(calls);
        set(e, calls, count + 1);
        ret(u32::from(stage != 0 && count < 3))
    });
    let description = e.mem.alloc(16);
    set(e, description + 8, 1921);
    set(e, description + 12, 1081);
    let vt = vtable(e, &[(0xd4, STUB + 92), (0xc8, STUB + 96)]);
    // Keep the state object at +0x8b8 that tiles installed for quad drawing.
    let renderer = e.mem.u32(0x011f_4748);
    set(e, renderer, vt);
    reply(e, STUB + 92, description);
    let vt = vtable(e, &[(0xc8, STUB + 100)]);
    let group = obj(e, 4, vt);
    reply(e, STUB + 96, group);
    let vt = vtable(e, &[(12, STUB + 104)]);
    let target = obj(e, 24, vt);
    set(e, target + 20, 0x3678);
    reply(e, STUB + 100, if stage == 2 { 0 } else { target });
    let ty = e.mem.alloc(8);
    if stage != 3 {
        set(e, ty + 4, 0x0126_f59c);
    }
    reply(e, STUB + 104, ty);
    let ticks = e.mem.alloc(4);
    e.register_double(0x00fd_f060, move |e, _| {
        let t = e.mem.u32(ticks);
        set(e, ticks, t + 41);
        ret(t)
    });
    for addr in [0x00fd_f3a4, 0x00fd_f3a8, 0x00fd_f104, 0x0040_fbe0] {
        reply(e, addr, 0);
    }
    reply(e, 0x00fd_f3ac, u32::from(stage == 1 || stage == 5));
    reply(e, 0x00fd_f3c0, u32::from(stage == 3));
    let m = e.mem.alloc(40);
    set(e, p + 12, m);
    set(e, m, bink);
    set(e, m + 4, device);
    set(e, m + 8, grid);
    set(e, m + 20, 0x3f80_0001);
    set(e, m + 32, if stage == 5 { 2 } else { 1 });
    e.register_double(0x00ec_0cd0, move |e, a| {
        if stage == 0 {
            return ret(0);
        }
        set(e, a[0], bink);
        set(e, a[0] + 4, device);
        set(e, a[0] + 8, grid);
        set(e, a[0] + 20, 0x3f81_4231);
        ret(1)
    });
    (p, m)
}
#[test]
fn movie_frames() {
    Diff::new(entry!(0x00ec_1060, movie::update(Ptr, u8, u8, u8) -> bool))
        .family(&DRAW)
        .goes_by_address(&[0x0040_fbe0, 0x00ec_0460])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[
            Input::Of(&[2, 0, 1, 3, 4, 5]),
            Input::Flag,
            Input::Flag,
            Input::Flag,
        ])
        .setup(|e, c| {
            let (_, m) = playback(e, c.word(0));
            set(e, m + 12, c.word(1));
            vec![m, 5, c.word(2), c.word(3)]
        })
        .run()
        .assert_same();

    Diff::new(
        entry!(0x00ec_0e00, movie::play_frames(Ptr, u32, u8, u8, u8, u8, u8, u8, u8, f32) -> bool),
    )
    .family(&DRAW)
    .goes_by_address(&[0x0040_fbe0, 0x00ec_0460, 0x00ec_0cd0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[
        Input::Of(&[6, 0, 2, 3]),
        Input::Flag,
        Input::Flag,
        Input::Of(&[0x3c23_d70a, 0, 0x7fc0_0001]),
    ])
    .setup(|e, c| {
        let (_, m) = playback(e, c.word(0));
        vec![
            m,
            0x123,
            1,
            2,
            0,
            4,
            c.word(1),
            c.word(1),
            c.word(2),
            c.word(3),
        ]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00ec_2650, movie::advance_player(Ptr, u32, u32) -> bool))
        .family(&DRAW)
        .goes_by_address(&[0x0040_fbe0, 0x00ec_0460])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, c| {
            let (p, m) = playback(e, 2);
            set(e, p + 12, m * c.word(0));
            set(e, m + 32, c.word(1));
            vec![p, 0x154, 0x211]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00ec_2320, movie::play(Ptr, u32, u8, u8, u8, u8, u8, u8, u8, u8) -> bool))
        .family(&DRAW)
        .goes_by_address(&[
            0x0040_fbe0,
            0x00ec_0460,
            0x00ec_0cd0,
            0x00ec_1f20,
            0x00ec_1f40,
            0x00ec_1fb0,
            0x00ec_1fd0,
        ])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[6, 0]), Input::Flag, Input::Flag])
        .setup(|e, c| {
            let (p, _) = playback(e, c.word(0));
            let saved = e.mem.alloc(40);
            set(e, p + 20, saved);
            e.mem.set_u8(p + 24, c.word(1).to_le_bytes()[0]);
            set(e, p + 40, 0x3c23_d70a);
            vec![p, 0x345, 1, 2, 0, 4, 0, c.word(2), 1, 0]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00ec_2760, movie::play_sequence(Ptr, u32)))
        .family(&DRAW)
        .goes_by_address(&[
            0x0040_fbe0,
            0x00ec_0460,
            0x00ec_0cd0,
            0x00ec_1a00,
            0x00ec_1f20,
            0x00ec_1f40,
            0x00ec_1fb0,
            0x00ec_1fd0,
            0x00ec_6130,
            0x00ec_6370,
            0x00ec_858a,
            0x00ec_e23e,
        ])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, c| {
            let (p, _) = playback(e, 6);
            let names = text(e, b"aaa.bik,foo.bin");
            let index = e.mem.alloc(4);
            e.mem.set_u8(p + 0x21, c.word(0).to_le_bytes()[0]);
            e.mem.set_u8(p + 0x20, c.word(1).to_le_bytes()[0]);
            reply(e, 0x00fd_f1d0, if c.word(1) != 0 { 7 } else { 8 });
            e.register(0x00ec_6130, |e, a| {
                ret(if e.mem.u8(a[0] + 7) == 0 { 7 } else { 15 })
            });
            e.register(0x00ec_6370, |e, a| {
                for i in 0..16 {
                    let v = e.mem.u8(a[1] + i);
                    e.mem.set_u8(a[0] + i, v);
                }
                ret(a[0])
            });
            e.register_double(0x00ec_e23e, move |e, a| {
                if a[0] != 0 {
                    e.mem.set_u8(a[0] + 7, 0);
                    set(e, index, a[0] + 8);
                    return ret(a[0]);
                }
                let next = e.mem.u32(index);
                set(e, index, 0);
                ret(next)
            });
            e.register(0x00ec_858a, |e, a| {
                ret(u32::from(e.mem.u8(a[0] + 2) != b'k'))
            });
            e.register(0x00ec_1a00, |e, a| {
                e.mem.set_u8(a[0] + 0x3c, 1);
                ret(0)
            });
            vec![p, names]
        })
        .run()
        .assert_same();
}

#[test]
fn open_and_publish_movie() {
    Diff::new(entry!(0x00ec_2ca0, movie::load_movie(u32) -> u32))
        .family(&DRAW)
        .family(&crt::CRT)
        .family(&dispatch::DISPATCH)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            movie_heap(e, c.word(0) != 0);
            crt_thread::install(e);
            let name = open_movie_env(e, 0x1234);
            // A wildcard makes the native stat path reject the name before opening a file.
            e.mem.set_cstr(0x010f_1fe8, b"*?");
            // With no movie storage, take the empty-name return before the handle store.
            e.mem
                .set_cstr(name, if c.word(0) == 0 { b"intro*.bik" } else { b"" });
            vec![name]
        })
        .goes_by_address(&[0x00ec_bf20])
        .run()
        .assert_same();
    Diff::new(entry!(0x00ec_2200, movie::open_file(Ptr, u32, u32, u32, u32) -> u8))
        .family(&DRAW)
        .family(&crt::CRT)
        .family(&dispatch::DISPATCH)
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, c| {
            movie_heap(e, c.word(0) != 0);
            let name = open_movie_env(e, if c.word(1) != 0 { 0x1234 } else { 0 });
            if c.word(0) != 0 {
                e.mem.set_u8(name, 0);
            }
            vec![e.mem.alloc(0x54), name, 0, 0, 0]
        })
        .run()
        .assert_same();
}
