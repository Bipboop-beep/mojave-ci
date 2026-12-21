//! Differential tests for `unplaced-b-018` and `unplaced-b-019` (17 native functions in `dispatch::unplaced_b_g4_c`).

#[path = "../gamebryo/configure.rs"]
mod configure;
use configure::Configure;

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::dispatch::{unplaced_b_g4_c as g4c, DISPATCH};
use std::cell::Cell;
use std::rc::Rc;

const SENTINEL: u32 = 0x6b6b_6b6b;

const EXTERNAL_DOUBLES: &[u32] = &[
    0x0040_1000,
    0x0044_a2e0,
    0x0044_a4c0,
    0x0044_a640,
    0x00ac_b770,
    0x00ac_e790,
    0x00ec_8762,
    0x00ec_87e1,
    0x00ec_b65a,
    0x00ec_eeb8,
    0x00ec_ef9e,
    0x00ec_f80b,
    0x00ed_0883,
    0x00ed_08c8,
    0x00ed_0c93,
    0x00ed_0cb9,
    0x00ed_1500,
];

trait G4CDiff {
    fn g4c(self) -> Diff;
}

impl G4CDiff for Diff {
    fn g4c(self) -> Diff {
        self.family_with_doubles(&DISPATCH)
            .goes_by_address(EXTERNAL_DOUBLES)
            .max_calls(4000)
    }
}

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn alloc_sentinel(e: &mut Engine, bytes: u32) -> u32 {
    let p = e.mem.alloc(bytes);
    let mut off = 0;
    while off < bytes {
        e.mem.set_u32(p + off, SENTINEL);
        off += 4;
    }
    p
}

fn install_interlocked(e: &mut Engine) {
    e.register(0x00fd_f1c0, |e, a| {
        let v = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], v);
        ret(v)
    });
    e.register(0x00fd_f1c4, |e, a| {
        let v = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], v);
        ret(v)
    });
    e.register(0x00fd_f0e4, |e, a| {
        let prev = e.mem.u32(a[0]);
        e.mem.set_u32(a[0], a[1]);
        ret(prev)
    });
}

fn make_vtable(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
    let vt = e.mem.alloc(0x40);
    for &(off, addr) in slots {
        e.mem.set_u32(vt + off, addr);
    }
    vt
}

#[test]
fn string_throw_helpers() {
    let pending = Rc::new(Cell::new(0u32));
    let throw_setup = Rc::clone(&pending);
    Diff::new(entry!(0x00ec_30b0, g4c::fn_00ec30b0()))
        .g4c()
        .local_at(0x0044_a4c0, 0, 0x1c)
        .local_at(0x0044_a2e0, 0, 0x28)
        .local_at(0x0044_a2e0, 1, 0x1c)
        .local_at(0x00ec_7894, 0, 0x28)
        .expect_stops(|_| true)
        .setup(move |e, _| {
            let reached = Rc::clone(&throw_setup);
            reached.set(reached.get() + 1);
            e.map(0x010f_1000, 0x1000);
            e.mem.write(0x010f_1e18, b"string too long\0");
            e.register(0x0044_a4c0, |e, a| {
                e.mem.set_u32(a[0] + 4, a[1]);
                ret(a[0])
            });
            e.register(0x0044_a2e0, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                ret(a[0])
            });
            e.register_double(0x00ec_7894, move |e, a| {
                let message = e.mem.u32(a[0]);
                if a[1] == 0x0114_0cb0 && e.mem.u32(message + 4) == 0x010f_1e18 {
                    reached.set(reached.get() - 1);
                }
                panic!("cxx throw length_error")
            });
            vec![]
        })
        .run()
        .assert_same();
    assert_eq!(pending.get(), 0, "missing length_error throw");

    let pending = Rc::new(Cell::new(0u32));
    let throw_setup = Rc::clone(&pending);
    Diff::new(entry!(0x00ec_30e8, g4c::fn_00ec30e8()))
        .g4c()
        .local_at(0x0044_a4c0, 0, 0x1c)
        .local_at(0x00ec_3093, 0, 0x28)
        .local_at(0x00ec_3093, 1, 0x1c)
        .local_at(0x00ec_7894, 0, 0x28)
        .expect_stops(|_| true)
        .setup(move |e, _| {
            let reached = Rc::clone(&throw_setup);
            reached.set(reached.get() + 1);
            e.map(0x010f_1000, 0x1000);
            e.mem.write(0x010f_1e28, b"invalid string position\0");
            e.register(0x0044_a4c0, |e, a| {
                e.mem.set_u32(a[0] + 4, a[1]);
                ret(a[0])
            });
            e.register(0x00ec_3093, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                ret(a[0])
            });
            e.register_double(0x00ec_7894, move |e, a| {
                let message = e.mem.u32(a[0]);
                if a[1] == 0x0117_327c && e.mem.u32(message + 4) == 0x010f_1e28 {
                    reached.set(reached.get() - 1);
                }
                panic!("cxx throw out_of_range")
            });
            vec![]
        })
        .run()
        .assert_same();
    assert_eq!(pending.get(), 0, "missing out_of_range throw");
}

#[test]
fn ios_streams_mutex_and_fiopen_wide() {
    Diff::new(entry!(0x00ec_31b3, g4c::ios_base_addstd(Ptr)))
        .g4c()
        .local_at(0x00ec_32e3, 0, 4)
        .local_at(0x00ec_330b, 0, 4)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            e.map(0x0126_f000, 0x1000);
            e.register(0x00ec_32e3, |_, a| ret(a[0]));
            e.register(0x00ec_330b, |_, _| Ret::default());
            let ios = alloc_sentinel(e, 0x40);
            e.mem.set_u32(ios + 4, 0);
            match c.word(0) {
                0 => {}
                1 => {
                    // Existing matching slot at index 2
                    e.mem.set_u32(0x0126_fafc + 8, ios);
                    e.mem.set_u8(0x0126_fb24 + 2, 1);
                }
                _ => {
                    // All 8 slots occupied by other objects
                    for i in 1..8u32 {
                        e.mem.set_u32(0x0126_fafc + 4 * i, 0x7000 + i);
                    }
                }
            }
            vec![ios]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00ec_3205, g4c::ios_base_dtor(Ptr)))
        .g4c()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            e.map(0x0126_f000, 0x1000);
            let ios = alloc_sentinel(e, 0x40);
            match c.word(0) {
                0 => e.mem.set_u32(ios + 4, 0),
                1 => {
                    e.mem.set_u32(ios + 4, 2);
                    e.mem.set_u32(0x0126_fafc + 8, ios);
                    e.mem.set_u8(0x0126_fb24 + 2, 2);
                }
                _ => {
                    e.mem.set_u32(ios + 4, 2);
                    e.mem.set_u32(0x0126_fafc + 8, ios);
                    e.mem.set_u8(0x0126_fb24 + 2, 1);
                }
            }
            e.register(0x00ec_3147, |_, _| Ret::default());
            e.register(0x00ec_3192, |_, _| Ret::default());
            vec![ios]
        })
        .run()
        .assert_same();

    let init_calls = Rc::new(Cell::new(0u32));
    let init_calls_setup = Rc::clone(&init_calls);
    Diff::new(entry!(0x00ec_3289, g4c::fn_00ec3289(Ptr) -> Ptr))
        .g4c()
        .inputs(&[Input::Of(&[0xffff_ffff, 3])])
        .setup(move |e, c| {
            install_interlocked(e);
            e.map(0x011c_1000, 0x1000);
            e.map(0x0126_f000, 0x1000);
            e.mem.set_u32(0x011c_15e4, c.word(0));
            let calls = Rc::clone(&init_calls_setup);
            e.register_double(0x00ec_3acf, move |e, a| {
                calls.set(calls.get() + 1);
                e.mem.set_u32(a[0], 0x5555);
                Ret::default()
            });
            vec![alloc_sentinel(e, 0x10)]
        })
        .run()
        .assert_same();
    assert!(init_calls.get() >= 4);

    let destroy_calls = Rc::new(Cell::new(0u32));
    let destroy_calls_setup = Rc::clone(&destroy_calls);
    Diff::new(entry!(0x00ec_32ba, g4c::fn_00ec32ba()))
        .g4c()
        .inputs(&[Input::Of(&[0, 3])])
        .setup(move |e, c| {
            install_interlocked(e);
            e.map(0x011c_1000, 0x1000);
            e.map(0x0126_f000, 0x1000);
            e.mem.set_u32(0x011c_15e4, c.word(0));
            let calls = Rc::clone(&destroy_calls_setup);
            e.register_double(0x00ec_3adf, move |e, a| {
                calls.set(calls.get() + 1);
                e.mem.set_u32(a[0], 0x1111);
                Ret::default()
            });
            vec![]
        })
        .run()
        .assert_same();
    assert!(destroy_calls.get() >= 4);

    let modes: &[u32] = &[0, 1, 2, 0x05, 0x08, 0x42, 0x81, 0x21, 0x33];
    let fclose_calls = Rc::new(Cell::new(0u32));
    let fseek_calls = Rc::new(Cell::new(0u32));
    let fclose_setup = Rc::clone(&fclose_calls);
    let fseek_setup = Rc::clone(&fseek_calls);
    Diff::new(entry!(0x00ec_3322, g4c::fiopen_wide(Ptr, u32, u32) -> u32))
        .g4c()
        .inputs(&[Input::Of(modes), Input::Of(&[0, 1, 2])])
        .setup(move |e, c| {
            e.map(0x010f_1000, 0x1000);
            e.map(0x011c_1000, 0x1000);
            let valid: [u32; 15] = [
                1, 2, 0x12, 0x0a, 0x21, 0x22, 0x32, 0x2a, 3, 0x13, 0x0b, 0x23, 0x33, 0x2b, 0,
            ];
            let texts = [
                0x010f_1e44,
                0x010f_1e84,
                0x010f_1e84,
                0x010f_1e88,
                0x010f_1e8c,
                0x010f_1e94,
                0x010f_1e94,
                0x010f_1e9c,
                0x010f_1ea4,
                0x010f_1eac,
                0x010f_1eb4,
                0x010f_1ebc,
                0x010f_1ec4,
                0x010f_1ecc,
                0,
            ];
            for (i, &m) in valid.iter().enumerate() {
                e.mem.set_u32(0x010f_1e48 + 4 * (i as u32), m);
                e.mem.set_u32(0x011c_15ec + 4 * (i as u32), texts[i]);
            }
            e.mem.set_u32(0x010f_1e44, 0x0000_0072);
            let mode = c.word(1);
            let fp = alloc_sentinel(e, 0x20);
            e.register_double(0x00ec_ef9e, move |_, _| ret(if mode == 0 { 0 } else { fp }));
            let fs = Rc::clone(&fseek_setup);
            e.register_double(0x00ec_b65a, move |_, _| {
                fs.set(fs.get() + 1);
                ret(if mode == 2 { 1 } else { 0 })
            });
            let fc = Rc::clone(&fclose_setup);
            e.register_double(0x00ec_9907, move |_, _| {
                fc.set(fc.get() + 1);
                ret(0)
            });
            let wname = e.mem.alloc(0x20);
            e.mem.set_u16(wname, b'a' as u16);
            e.mem.set_u16(wname + 2, 0);
            vec![wname, c.word(0), 0x40]
        })
        .run()
        .assert_same();
    assert!(fclose_calls.get() > 0 && fseek_calls.get() > 0);
}

#[test]
fn locale_and_ctype_helpers() {
    Diff::new(entry!(0x00ec_3504, g4c::locimp_dtor(Ptr)))
        .g4c()
        .local_at(0x00ec_32e3, 0, 4)
        .local_at(0x00ec_330b, 0, 4)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            e.register(0x00ec_32e3, |_, a| ret(a[0]));
            e.register(0x00ec_330b, |_, _| Ret::default());
            let locimp = alloc_sentinel(e, 0x30);
            if c.word(0) != 0 {
                let f0 = alloc_sentinel(e, 0x10);
                let f1 = alloc_sentinel(e, 0x10);
                let vt = make_vtable(e, &[(0, 0x0390_0600)]);
                e.mem.set_u32(f0, vt);
                e.mem.set_u32(f1, vt);
                e.register(0x0390_0600, |_, _| Ret::default());
                let arr = e.mem.alloc(0x10);
                e.mem.set_u32(arr, f0);
                e.mem.set_u32(arr + 4, 0);
                e.mem.set_u32(arr + 8, f1);
                e.mem.set_u32(locimp + 8, arr);
                e.mem.set_u32(locimp + 0xc, 3);
                e.register_double(0x00ac_b770, move |_, a| {
                    ret(if a[0] == f0 { f0 } else { 0 })
                });
            } else {
                e.mem.set_u32(locimp + 8, 0);
                e.mem.set_u32(locimp + 0xc, 0);
            }
            e.register(0x00ec_d291, |_, _| Ret::default());
            vec![locimp]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00ec_36a6, g4c::locale_init() -> Ptr))
        .g4c()
        .local_at(0x00ec_32e3, 0, 4)
        .local_at(0x00ec_330b, 0, 4)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            e.map(0x0106_3000, 0x1000);
            e.map(0x0126_f000, 0x1000);
            e.mem.write(0x0106_3d10, b"C\0");
            let mode = c.word(0);
            match mode {
                0 => e.mem.set_u32(0x0126_fb98, 0x8888),
                1 => {
                    e.mem.set_u32(0x0126_fb98, 0);
                    e.mem.set_u32(0x0126_fb9c, 0x7777);
                }
                _ => {
                    e.mem.set_u32(0x0126_fb98, 0);
                    e.mem.set_u32(0x0126_fb9c, 0);
                }
            }
            e.register_double(0x00ec_32e3, move |e, a| {
                if mode == 3 {
                    e.mem.set_u32(0x0126_fb98, 0x9999);
                }
                ret(a[0])
            });
            e.register(0x00ec_330b, |_, _| Ret::default());
            e.register(0x0040_1000, |e, a| ret(alloc_sentinel(e, a[0].max(0x40))));
            e.register(0x00ec_35ff, |_, a| ret(a[0]));
            e.register(0x00ec_34da, |_, a| ret(a[0]));
            e.register(0x0044_a640, |_, a| ret(a[0]));
            e.register(0x00ac_e790, |_, _| Ret::default());
            vec![]
        })
        .run()
        .assert_same();

    let chars: &[u32] = &[
        0xffff_ffff,
        b'A' as u32,
        b'Z' as u32,
        b'a' as u32,
        b'z' as u32,
        b'5' as u32,
        0x0141,
    ];
    {
        let map_case = |case_diff: Diff| {
            case_diff
                .g4c()
                .local_at(0x00ed_0883, 3, 4)
                .local_at(0x00ed_0883, 5, 4)
                .inputs(&[Input::Of(chars), Input::Of(&[0, 1, 2, 3])])
                .setup(|e, c| {
                    let mode = c.word(1);
                    let tbl = e.mem.alloc(0x220);
                    for ch in 0..0x100u32 {
                        let mut bits = 0u16;
                        if (b'A' as u32..=b'Z' as u32).contains(&ch) {
                            bits |= 1;
                        }
                        if (b'a' as u32..=b'z' as u32).contains(&ch) {
                            bits |= 2;
                        }
                        if ch == 1 {
                            bits |= 0x8000;
                        }
                        e.mem.set_u16(tbl + 2 * ch, bits);
                    }
                    let ctype = if mode == 0 {
                        0
                    } else {
                        let ct = alloc_sentinel(e, 0x10);
                        e.mem.set_u32(ct, if mode == 1 { 0 } else { 0x409 });
                        e.mem.set_u32(ct + 4, 1252);
                        e.mem.set_u32(ct + 8, tbl);
                        ct
                    };
                    let loc_handles = alloc_sentinel(e, 0x18);
                    e.mem
                        .set_u32(loc_handles + 8, if mode == 0 { 0x409 } else { 0 });
                    e.register_double(0x00ed_0cb9, move |_, _| ret(loc_handles));
                    e.register(0x00ed_0c93, |_, _| ret(1252));
                    e.register(0x00ec_87e1, |_, a| {
                        ret(u32::from((b'a' as u32..=b'z' as u32).contains(&a[0])))
                    });
                    e.register(0x00ec_8762, |_, a| {
                        ret(u32::from((b'A' as u32..=b'Z' as u32).contains(&a[0])))
                    });
                    e.register_double(0x00ed_08c8, move |_, _| ret(tbl));
                    let map_ret = if mode == 3 { 2 } else { 1 };
                    e.register_double(0x00ed_0883, move |e, a| {
                        let b0 = e.mem.u8(a[3]);
                        e.mem.set_u8(a[5], b0 ^ 0x20);
                        e.mem.set_u8(a[5] + 1, 0x55);
                        ret(map_ret)
                    });
                    vec![c.word(0), ctype]
                })
        };
        Diff::new(entry!(0x00ec_379c, g4c::tolower_ctype(i32, Ptr) -> i32))
            .with(map_case)
            .run()
            .assert_same();
        Diff::new(entry!(0x00ec_3909, g4c::toupper_ctype(i32, Ptr) -> i32))
            .with(map_case)
            .run()
            .assert_same();
    }
}

#[test]
fn atexit_lists_and_eh_helpers() {
    Diff::new(entry!(0x00ec_3a1b, g4c::fn_00ec3a1b(u32) -> u32))
        .g4c()
        .setup(|e, _| {
            e.map(0x0126_f000, 0x1000);
            let vbt = e.mem.alloc(0x10);
            e.mem.set_u32(vbt + 4, 0x20);
            e.mem.set_u32(0x0126_fc10, vbt);
            e.mem.set_u32(0x0126_fc50, 0x7777_8888);
            e.mem.set_u32(0x0126_fc10 + 0x20 + 0x10, 0x10);
            vec![0x1234]
        })
        .run()
        .assert_same();

    let cb_count = Rc::new(Cell::new(0u32));
    let cb2 = Rc::clone(&cb_count);
    Diff::new(entry!(0x00ec_3b4f, g4c::fn_00ec3b4f()))
        .g4c()
        .inputs(&[Input::Of(&[7, 10])])
        .setup(move |e, c| {
            e.map(0x011c_1000, 0x1000);
            e.map(0x0126_f000, 0x1000);
            e.mem.set_u32(0x011c_165c, c.word(0));
            e.mem.set_u32(0x0126_fc6c + 7 * 4, 0x0390_0610);
            e.mem.set_u32(0x0126_fc6c + 8 * 4, 0);
            e.mem.set_u32(0x0126_fc6c + 9 * 4, 0x0390_0610);
            let cnt = Rc::clone(&cb2);
            e.register_double(0x0390_0610, move |_, _| {
                cnt.set(cnt.get() + 1);
                Ret::default()
            });
            vec![]
        })
        .run()
        .assert_same();
    assert!(cb_count.get() >= 2);

    Diff::new(entry!(0x00ec_3b5a, g4c::fn_00ec3b5a()))
        .g4c()
        .setup(|e, _| {
            install_interlocked(e);
            e.map(0x0126_f000, 0x1000);
            let n2 = alloc_sentinel(e, 0x10);
            e.mem.set_u32(n2, 0);
            e.mem.set_u32(n2 + 8, 0x4444);
            let n1 = alloc_sentinel(e, 0x10);
            e.mem.set_u32(n1, n2);
            e.mem.set_u32(n1 + 8, 0x3333);
            e.mem.set_u32(0x0126_fc98 + 8, n1);
            e.register(0x00ec_f80b, |_, _| Ret::default());
            e.register(0x00ec_d291, |_, _| Ret::default());
            vec![]
        })
        .run()
        .assert_same();

    for extra in 0..=2u32 {
        Diff::new((0x00ec_3cd8, g4c::call_member_function_entry as AbiFn))
            .g4c()
            .setup(move |e, _| {
                e.register(0x0390_0620, |_, a| {
                    let sum = a.iter().fold(0u32, |acc, &w| acc.wrapping_add(w));
                    ret(sum)
                });
                let mut w = vec![0x5000, 0x0390_0620];
                for i in 0..extra {
                    w.push(0x100 + i * 7);
                }
                w
            })
            .run()
            .assert_same();
    }

    Diff::new(entry!(0x00ec_3e73, g4c::translator_guard_handler(Ptr, Ptr, Ptr, u32) -> u32))
        .g4c()
        .local_at(0x00ec_3d9c, 1, 4)
        .inputs(&[Input::Of(&[0, 2]), Input::Flag])
        .expect_stops(|c| c.word(0) == 0)
        .setup(|e, c| {
            let rec = alloc_sentinel(e, 0x20);
            let guard = alloc_sentinel(e, 0x30);
            let ctx = alloc_sentinel(e, 0x20);
            e.mem.set_u32(rec + 4, c.word(0));
            e.mem.set_u32(guard + 8, 0x1234 ^ guard);
            e.mem.set_u32(guard + 0x0c, 0x6000);
            e.mem.set_u32(guard + 0x10, 0x6010);
            e.mem.set_u32(guard + 0x14, 1);
            e.mem.set_u32(guard + 0x18, 0x6020);
            e.mem.set_u32(guard + 0x1c, 0x6030);
            e.mem.set_u32(guard + 0x20, 0x6040);
            e.mem.set_u32(guard + 0x24, c.word(1));
            e.register(0x00ec_408c, |_, _| Ret::default());
            e.register(0x00ec_eeb8, |_, _| Ret::default());
            e.register(0x00ec_3cdf, |_, _| Ret::default());
            e.register(0x00ec_3d9c, |e, a| {
                e.mem.set_u32(a[1], 0x0040_1234);
                Ret::default()
            });
            vec![rec, guard, ctx, 0]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00ec_3f12,
        g4c::get_range_of_trys_to_check(Ptr, i32, i32, Ptr, Ptr) -> u32
    ))
    .g4c()
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 3, 5])])
    .expect_stops(|c| c.word(0) == 1 && c.word(1) == 0)
    .setup(|e, c| {
        let info = alloc_sentinel(e, 0x20);
        let buf = alloc_sentinel(e, 0x14 * 4);
        let map = buf + 0x14;
        // Pad entry before map for the index == -1 read
        e.mem.set_u32(buf + 4, 0);
        e.mem.set_u32(buf + 8, 0);
        // Try 0: tryLow=0, tryHigh=1, catchHigh=6
        e.mem.set_u32(map, 0);
        e.mem.set_u32(map + 4, 1);
        e.mem.set_u32(map + 8, 6);
        // Try 1: tryLow=0, tryHigh=2, catchHigh=4
        e.mem.set_u32(map + 0x14, 0);
        e.mem.set_u32(map + 0x14 + 4, 2);
        e.mem.set_u32(map + 0x14 + 8, 4);
        e.mem.set_u32(info + 0x0c, 2);
        e.mem.set_u32(info + 0x10, map);
        e.register(0x00ed_1500, |_, _| panic!("inconsistency"));
        let start = alloc_sentinel(e, 4);
        let end = alloc_sentinel(e, 4);
        vec![info, c.word(0), c.word(1), start, end]
    })
    .run()
    .assert_same();
}
