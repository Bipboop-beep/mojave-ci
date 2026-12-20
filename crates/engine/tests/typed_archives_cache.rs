use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::archives::{file_cache, ARCHIVES};

fn filled(e: &mut Engine, size: u32) -> u32 {
    let p = e.mem.alloc(size);
    for i in (0..size).step_by(4) {
        e.mem.set_u32(p + i, 0x6b6b_6b00 + i);
    }
    p
}
fn directory(e: &mut Engine, c: &engine_core::typed::diff::Case) -> Vec<u32> {
    e.map(0x010a_4000, 4096);
    e.mem.write(0x010a_47b0, b"\\*\0");
    let path = e.mem.alloc(12);
    e.mem.write(path, b"Data\\Sounds\0");
    vec![filled(e, 0x258), if c.word(0) == 0 { 0 } else { path }]
}
#[test]
fn directory_search() {
    Diff::new(entry!(0x00b0_06b0, file_cache::set_directory(Ptr, u32) -> u32))
        .family(&ARCHIVES)
        .family(&engine_typed::crt::CRT)
        .inputs(&[Input::Flag])
        .setup(directory)
        .run()
        .assert_same();

    Diff::new(entry!(0x00b0_0820, file_cache::construct_search(Ptr, u32) -> Ptr))
        .family(&ARCHIVES)
        .family(&engine_typed::crt::CRT)
        .inputs(&[Input::Flag])
        .setup(directory)
        .run()
        .assert_same();

    Diff::new(entry!(0x00b0_0720, file_cache::next_file(Ptr, Ptr) -> u32))
        .family(&ARCHIVES)
        .inputs(&[
            Input::Of(&[0, 0x42, u32::MAX]),
            Input::Of(&[0, 9, u32::MAX]),
        ])
        .setup(|e, c| {
            let search = filled(e, 0x258);
            e.mem.set_u32(search, c.word(0));
            let result = c.word(1);
            e.register_double(0x00fd_f070, move |e, a| {
                e.mem.set_u32(a[1], 0x189);
                result.into_ret()
            });
            e.register_double(0x00fd_f068, move |e, a| {
                e.mem.set_u32(a[1], 0x643);
                result.into_ret()
            });
            vec![search, filled(e, 4)]
        })
        .run()
        .assert_same();

    let close = |e: &mut Engine, c: &engine_core::typed::diff::Case| {
        let search = filled(e, 0x258);
        e.mem.set_u32(search, c.word(0));
        e.register_double(0x00fd_f064, move |e, _| {
            e.mem.set_u32(search + 0x248, 17);
            Ret::default()
        });
        vec![search]
    };

    Diff::new(entry!(0x00b0_07d0, file_cache::close_search(Ptr) -> u32))
        .family(&ARCHIVES)
        .inputs(&[Input::Of(&[0, 42, u32::MAX])])
        .setup(close)
        .run()
        .assert_same();

    Diff::new(entry!(0x00b0_0860, file_cache::destroy_search(Ptr) -> u32))
        .family(&ARCHIVES)
        .inputs(&[Input::Of(&[0, 42, u32::MAX])])
        .setup(close)
        .run()
        .assert_same();
}
#[test]
fn system_files() {
    Diff::new(entry!(0x00b0_08d0, file_cache::package_name(Ptr) -> u32))
        .family(&ARCHIVES)
        .setup(|e, _| vec![filled(e, 8)])
        .run()
        .assert_same();

    Diff::new(
        entry!(0x00b0_0900, file_cache::construct_system_file(Ptr, u32, u32, u32, u32) -> Ptr),
    )
    .family(&ARCHIVES)
    .goes_by_address(&[0x00af_eac0])
    .inputs(&[Input::Of(&[0, 0x8042_aa57])])
    .setup(|e, c| {
        e.register(0x00af_eac0, |e, a| {
            assert_eq!(e.mem.u32(a[0]), 0);
            e.mem.set_u32(a[0] + 16, a[1]);
            0x593u32.into_ret()
        });
        vec![filled(e, 0x18), 0x2600, 0x928, 0x8542, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00b0_0950, file_cache::close_system_file(Ptr)))
        .family(&ARCHIVES)
        .family(&engine_typed::dispatch::DISPATCH)
        .setup(|e, _| {
            e.register(0x00fd_f07c, |_, a| a[0].into_ret());
            vec![filled(e, 0x18)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00b0_0980, file_cache::invoke_callback(u32, u32, u32) -> u8))
        .family(&ARCHIVES)
        .goes_by_address(&[0x00ec_658f])
        .inputs(&[Input::Of(&[6, 7]), Input::Of(&[0, 0x0300_0100])])
        .setup(|e, c| {
            e.map(0x011f_8000, 4096);
            e.mem.set_u32(0x011f_826c, c.word(0));
            e.mem.set_u32(0x011f_8250, c.word(1));
            for addr in [0x00fd_f054, 0x00ec_658f, 0x00fd_f05c, 0x00fd_f100] {
                e.register(addr, |_, _| Ret::default());
            }
            e.register(0x0300_0100, |_, a| (a[1] + 0x100).into_ret());
            vec![11, 17, 43]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00b0_12f0, file_cache::set_paths(Ptr, u32, u32)))
        .family(&ARCHIVES)
        .setup(|e, _| {
            e.map(0x011a_d000, 4096);
            vec![0, 0xa123, 0x7645]
        })
        .run()
        .assert_same();
}
#[test]
fn cache_objects() {
    Diff::new(entry!(0x00b0_0f20, file_cache::construct_cache(Ptr) -> Ptr))
        .family(&ARCHIVES)
        .setup(|e, _| vec![filled(e, 0x64)])
        .run()
        .assert_same();

    Diff::new(entry!(0x00b0_1020, file_cache::destroy_cache(Ptr)))
        .family(&ARCHIVES)
        .setup(|e, _| vec![filled(e, 0x64)])
        .run()
        .assert_same();

    Diff::new(entry!(0x00b0_1c00, file_cache::construct_win32_cache(Ptr) -> Ptr))
        .family(&ARCHIVES)
        .setup(|e, _| vec![filled(e, 0x64)])
        .run()
        .assert_same();

    Diff::new(entry!(0x00b0_1c20, file_cache::destroy_win32_cache(Ptr)))
        .family(&ARCHIVES)
        .setup(|e, _| vec![filled(e, 0x64)])
        .run()
        .assert_same();

    Diff::new(entry!(0x00b0_1040, file_cache::start_cache(Ptr) -> u32))
        .family(&ARCHIVES)
        .setup(|e, _| {
            let cache = filled(e, 0x64);
            e.put_vtable(0x0300_0000, &[0; 12]);
            e.mem.set_u32(0x0300_002c, 0x0300_1000);
            e.mem.set_u32(cache, 0x0300_0000);
            e.register(0x0300_1000, |e, a| {
                assert_eq!(&a[1..], &[0, e.mem.u32(a[0] + 0x38), 1, 0]);
                a[2].into_ret()
            });
            vec![cache]
        })
        .run()
        .assert_same();
}
fn lookup(e: &mut Engine, c: &engine_core::typed::diff::Case) -> Vec<u32> {
    let cache = filled(e, 0x64);
    let array = filled(e, 8);
    let storage = filled(e, 8);
    e.mem.set_u32(cache + 0x24, c.word(1));
    e.mem.set_u32(cache + 0x50, array);
    e.mem.set_u32(array + 4, storage);
    for (index, state) in [1, 2].into_iter().enumerate() {
        let entry = filled(e, 0x10);
        e.mem.set_u32(entry + 12, state);
        e.mem.set_u32(storage + 4 * index as u32, entry);
    }
    e.put_vtable(0x0300_0000, &[0, 0, 0, 0, 0, 0x0300_1000]);
    e.mem.set_u32(cache, 0x0300_0000);
    e.register(0x0300_1000, |_, a| a[1].into_ret());
    vec![cache, c.word(0)]
}
#[test]
fn signed_lookup() {
    Diff::new(entry!(0x00b0_11b0, file_cache::is_redirected(Ptr, u32) -> bool))
        .family(&ARCHIVES)
        .inputs(&[
            Input::Of(&[u32::MAX, 0, 1, 2]),
            Input::Of(&[0, 2, u32::MAX]),
        ])
        .setup(lookup)
        .run()
        .assert_same();

    Diff::new(entry!(0x00b0_11e0, file_cache::redirected_at(Ptr, i32) -> bool))
        .family(&ARCHIVES)
        .inputs(&[
            Input::Of(&[u32::MAX, 0, 1, 2]),
            Input::Of(&[0, 2, u32::MAX]),
        ])
        .setup(lookup)
        .run()
        .assert_same();
}
#[test]
fn tasklet_lock() {
    Diff::new(entry!(0x00b0_0ec0, file_cache::destroy_tasklet_data(Ptr)))
        .family(&ARCHIVES)
        .inputs(&[Input::Of(&[0, 0x1337]), Input::Of(&[0, 2])])
        .setup(|e, c| {
            let data = filled(e, 0x14);
            e.mem.set_u32(data + 8, c.word(0));
            let mut retries = c.word(1);
            e.mem.set_u32(data + 16, retries);
            e.register_double(0x00fd_f1bc, move |e, a| {
                assert_eq!(e.mem.u32(data), 0x0106_c800);
                let old = e.mem.u32(a[0]);
                if old == a[2] {
                    e.mem.set_u32(a[0], a[1]);
                }
                old.into_ret()
            });
            e.register_double(0x00fd_f104, move |e, _| {
                assert!(retries > 0);
                retries -= 1;
                e.mem.set_u32(data + 16, retries);
                Ret::default()
            });
            vec![data]
        })
        .run()
        .assert_same();
}
fn waiting(e: &mut Engine, c: &engine_core::typed::diff::Case) -> Vec<u32> {
    let cache = filled(e, 0x64);
    e.mem.set_u32(cache + 0x5c, c.word(0));
    e.mem.set_u8(cache + 0x47, c.word(1) as u8);
    e.mem.set_u32(cache + 0x60, c.word(2));
    let mut calls = 0;
    e.register_double(0x00fd_f104, move |e, a| {
        calls += 1;
        assert!(calls <= 2);
        match a[0] {
            50 => {
                assert_eq!(e.mem.u8(cache + 0x47), 1);
                e.mem.set_u32(cache + 0x5c, if calls == 1 { 3 } else { 1 });
            }
            10 => {
                e.mem.set_u32(cache + 0x5c, 4);
                if calls == 2 {
                    e.mem.set_u8(cache + 0x47, 1);
                }
            }
            _ => panic!(),
        };
        Ret::default()
    });
    vec![cache]
}
#[test]
fn cache_waits() {
    Diff::new(entry!(0x00b0_1080, file_cache::pause_worker(u32)))
        .family(&ARCHIVES)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Flag, Input::Flag])
        .setup(waiting)
        .run()
        .assert_same();

    Diff::new(entry!(0x00b0_10d0, file_cache::request_pause(u32)))
        .family(&ARCHIVES)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Flag, Input::Flag])
        .setup(waiting)
        .run()
        .assert_same();

    Diff::new(entry!(0x00b0_1130, file_cache::stop_worker(u32)))
        .family(&ARCHIVES)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Flag, Input::Flag])
        .setup(waiting)
        .run()
        .assert_same();
}
fn guard(e: &mut Engine, c: &engine_core::typed::diff::Case) -> u32 {
    e.map(0x011f_8000, 4096);
    e.mem.set_u32(0x011f_824c, 1);
    e.mem.set_u32(0x011f_81e8 + 0x5c, c.word(0));
    let at = filled(e, 4);
    e.mem.set_u8(at, c.word(1) as u8);
    at
}

#[test]
fn state_guard() {
    Diff::new(entry!(0x00b0_1220, file_cache::enter_guard(Ptr, u32) -> Ptr))
        .family(&ARCHIVES)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Of(&[0, 7])])
        .setup(|e, c| vec![guard(e, c), 17])
        .run()
        .assert_same();

    Diff::new(entry!(0x00b0_12a0, file_cache::leave_guard(Ptr)))
        .family(&ARCHIVES)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Of(&[0, 7])])
        .setup(|e, c| vec![guard(e, c)])
        .run()
        .assert_same();
}
