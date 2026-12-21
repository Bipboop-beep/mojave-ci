//! Differential tests for `unplaced-b-017` (29 native functions in `dispatch::unplaced_b_g4_b`).

#[path = "../gamebryo/configure.rs"]
mod configure;
use configure::Configure;

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::dispatch::{unplaced_b_g4_b as g4b, DISPATCH};
use std::cell::Cell;
use std::rc::Rc;

const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
const SENTINEL: u32 = 0x6b6b_6b6b;

const EXTERNAL_DOUBLES: &[u32] = &[
    0x004b_4ab0,
    0x00a2_6df0,
    0x00a6_3520,
    0x00a6_41f0,
    0x00a6_4900,
    0x00a6_4df0,
    0x00a7_1d30,
    0x00a7_45c0,
    0x00a7_4600,
    0x00a7_b300,
    0x00a7_b4a0,
    0x00a8_9af0,
    0x00c2_5ac0,
    0x00c4_c8d0,
    0x00c4_c920,
    0x00c7_5c00,
    0x00c7_d3b0,
    0x00c7_e9a0,
    0x00c8_5750,
    0x00c9_c1d0,
    0x00cb_c510,
    0x00cf_09a0,
    0x00d0_8260,
    0x00d2_1ce0,
    0x00ec_6130,
    0x00ec_7230,
];

trait G4BDiff {
    fn g4b(self) -> Diff;
    fn g4b_float(self) -> Diff;
}

impl G4BDiff for Diff {
    fn g4b(self) -> Diff {
        self.family_with_doubles(&DISPATCH)
            .goes_by_address(EXTERNAL_DOUBLES)
            .max_calls(4000)
    }

    fn g4b_float(self) -> Diff {
        self.g4b().control_words(ROUNDING_BY_THREAD)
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

fn make_vtable(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
    let vt = e.mem.alloc(0x100);
    for &(off, addr) in slots {
        e.mem.set_u32(vt + off, addr);
    }
    vt
}

fn map_havok_constants(e: &mut Engine) {
    for page in [
        0x0101_1000,
        0x0101_2000,
        0x0101_6000,
        0x0101_7000,
        0x0102_2000,
        0x010c_4000,
        0x010c_7000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_f32(0x0101_1d78, 0.0);
    e.mem.set_f32(0x0101_2054, -1.0);
    e.mem.set_f32(0x0101_2068, 1.0);
    e.mem.set_f32(0x0101_6248, 0.5);
    e.mem.set_f32(0x0101_7718, 3.0);
    e.mem.set_f32(0x0101_7868, 20.0);
    e.mem.set_f64(0x0101_7a40, 100.0);
    e.mem.set_f32(0x0101_7d00, 0.001);
    for i in 0..4u32 {
        e.mem.set_u32(0x0101_7d10 + 4 * i, 0x7fff_ffff);
    }
    e.mem.set_f32(0x0102_2958, 10000.0);
    e.mem.set_f32(0x010c_4df8, 1.0471976);
    e.mem.set_f32(0x010c_71b0, 0.0);
    e.mem.set_f32(0x010c_71b4, 0.0);
    e.mem.set_f32(0x010c_71b8, 0.0);
    e.mem.set_f32(0x010c_71bc, 1.0);
}

#[test]
fn tall_grass_and_particle_loaders() {
    {
        let render_grass = |case_diff: Diff, callee: u32, render_calls_setup: Rc<Cell<u32>>| {
            case_diff
                .g4b_float()
                .inputs(&[Input::Of(&[0, 3]), Input::Flag])
                .setup(move |e, c| {
                    let this = alloc_sentinel(e, 0x100);
                    let bound = alloc_sentinel(e, 0x20);
                    e.mem.set_u32(this + 0x20, bound);
                    e.mem.set_u16(this + 0xc4, c.word(0) as u16);
                    e.mem.set_f32(this + 0xc8, 1.375);
                    e.mem.set_f32(this + 0xcc, -2.625);
                    e.mem.set_f32(this + 0xd0, 0.3125);
                    let radius = if c.word(1) != 0 {
                        f32::from_bits(0x7f80_1234)
                    } else {
                        4.1875
                    };
                    e.mem.set_f32(this + 0xd4, radius);
                    let cnt = Rc::clone(&render_calls_setup);
                    e.register_double(callee, move |_, a| {
                        cnt.set(cnt.get() + 1);
                        ret(a[0] ^ a[1])
                    });
                    vec![this, 0x4321]
                })
        };
        let render_calls = Rc::new(Cell::new(0u32));
        let render_calls_setup = Rc::clone(&render_calls);
        Diff::new(entry!(0x00c1_a500, g4b::fn_00c1a500(Ptr, u32) -> u32))
            .with(|diff| render_grass(diff, 0x00a7_1d30u32, render_calls_setup))
            .run()
            .assert_same();
        assert!(render_calls.get() > 0);
        let render_calls = Rc::new(Cell::new(0u32));
        let render_calls_setup = Rc::clone(&render_calls);
        Diff::new(entry!(0x00c1_a550, g4b::fn_00c1a550(Ptr, u32) -> u32))
            .with(|diff| render_grass(diff, 0x00a7_1d70, render_calls_setup))
            .run()
            .assert_same();
        assert!(render_calls.get() > 0);
        let render_calls = Rc::new(Cell::new(0u32));
        let render_calls_setup = Rc::clone(&render_calls);
        Diff::new(entry!(0x00c1_a6a0, g4b::fn_00c1a6a0(Ptr, u32) -> u32))
            .with(|diff| render_grass(diff, 0x00a7_45c0, render_calls_setup))
            .run()
            .assert_same();
        assert!(render_calls.get() > 0);
        let render_calls = Rc::new(Cell::new(0u32));
        let render_calls_setup = Rc::clone(&render_calls);
        Diff::new(entry!(0x00c1_a6f0, g4b::fn_00c1a6f0(Ptr, u32) -> u32))
            .with(|diff| render_grass(diff, 0x00a7_4600, render_calls_setup))
            .run()
            .assert_same();
        assert!(render_calls.get() > 0);
    }

    let unreg_calls = Rc::new(Cell::new(0u32));
    let u_clone = Rc::clone(&unreg_calls);
    Diff::new(entry!(0x00c1_a7d0, g4b::fn_00c1a7d0()))
        .g4b()
        .inputs(&[Input::Flag])
        .setup(move |e, c| {
            e.map(0x0120_2000, 0x1000);
            e.mem.set_u8(0x0120_24d0, c.word(0) as u8);
            let cnt = Rc::clone(&u_clone);
            e.register_double(0x00a6_3520, move |_, _| {
                cnt.set(cnt.get() + 1);
                Ret::default()
            });
            e.register(0x00c2_5ac0, |_, _| Ret::default());
            vec![]
        })
        .run()
        .assert_same();
    assert!(unreg_calls.get() >= 51);

    let reg_calls = Rc::new(Cell::new(0u32));
    let r_clone = Rc::clone(&reg_calls);
    Diff::new(entry!(0x00c1_aa00, g4b::fn_00c1aa00()))
        .g4b()
        .inputs(&[Input::Flag])
        .setup(move |e, c| {
            e.map(0x0120_2000, 0x1000);
            e.mem.set_u8(0x0120_24d0, c.word(0) as u8);
            let cnt = Rc::clone(&r_clone);
            e.register_double(0x00a6_4900, move |_, _| {
                cnt.set(cnt.get() + 1);
                Ret::default()
            });
            e.register(0x00fd_f1d0, |_, _| ret(0x1337));
            vec![]
        })
        .run()
        .assert_same();
    assert!(reg_calls.get() >= 53);
}

#[test]
fn setting_size_and_attach_points() {
    let prefixes: &[u32] = &[
        0,
        b'S' as u32,
        b's' as u32,
        b'i' as u32,
        b'f' as u32,
        b'u' as u32,
        b'b' as u32,
        b'c' as u32,
        b'h' as u32,
        b'z' as u32,
    ];
    Diff::new(entry!(0x00c3_2fb0, g4b::fn_00c32fb0(Ptr) -> u32))
        .family_with_doubles(&DISPATCH)
        .family(&engine_typed::crt::CRT)
        .inputs(&[Input::Of(prefixes), Input::Flag])
        .setup(|e, c| {
            let setting = alloc_sentinel(e, 0x10);
            let ch = c.word(0);
            if ch == 0 {
                e.mem.set_u32(setting + 8, 0);
            } else {
                let key = e.mem.alloc(0x10);
                e.mem.write(key, b"xKey:Sec\0");
                e.mem.set_u8(key, ch as u8);
                e.mem.set_u32(setting + 8, key);
            }
            if c.word(1) != 0 {
                let txt = e.mem.alloc(0x10);
                e.mem.write(txt, b"hello\0");
                e.mem.set_u32(setting + 4, txt);
            } else {
                e.mem.set_u32(setting + 4, 0);
            }
            vec![setting]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c6_4c40, g4b::fn_00c64c40(Ptr, Ptr, Ptr) -> bool))
        .g4b()
        .local_at(0x0085_3130, 2, 4)
        .local_at(0x00c4_c8d0, 1, 4)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            e.map(0x011f_4000, 0x1000);
            let rtti = 0x011f_4280u32;
            let child_rtti = e.mem.alloc(0x10);
            e.mem.set_u32(child_rtti + 4, rtti);
            let other_rtti = e.mem.alloc(0x10);
            e.mem.set_u32(other_rtti + 4, 0);
            let mode = c.word(0);
            let this = alloc_sentinel(e, 0x20);
            let stream = alloc_sentinel(e, 0x600);
            let obj = if mode == 0 {
                0
            } else {
                let o = alloc_sentinel(e, 0x20);
                let owner = alloc_sentinel(e, 0x10);
                e.mem.set_u32(owner + 8, 0x8888);
                e.mem.set_u32(o + 0x18, owner);
                let vt = make_vtable(e, &[(8, 0x0390_0500)]);
                e.mem.set_u32(o, vt);
                let ret_rtti = if mode == 1 { other_rtti } else { child_rtti };
                e.register_double(0x0390_0500, move |_, _| ret(ret_rtti));
                o
            };
            let found_ok = mode == 3;
            e.register_double(0x0085_3130, move |e, a| {
                if found_ok {
                    e.mem.set_u32(a[2], 0x42);
                }
                ret(u32::from(found_ok))
            });
            e.register(0x00c4_c8d0, |e, a| {
                e.mem.set_u32(a[0], e.mem.u32(a[1]));
                ret(1)
            });
            vec![this, stream, obj]
        })
        .run()
        .assert_same();

    let dtor_calls = Rc::new(Cell::new(0u32));
    let dtor_calls_setup = Rc::clone(&dtor_calls);
    Diff::new(entry!(0x00c6_4e70, g4b::bs_attach_points_dtor(Ptr)))
        .g4b()
        .inputs(&[Input::Of(&[0, 2])])
        .setup(move |e, c| {
            e.map(0x0109_b000, 0x1000);
            e.map(0x011f_6000, 0x1000);
            e.mem.set_u32(0x0109_b220, 0x9999_0000);
            let this = alloc_sentinel(e, 0x30);
            let n = c.word(0);
            let arr = e.mem.alloc(0x20);
            let pair0 = alloc_sentinel(e, 0x10);
            e.mem.set_u32(arr, pair0);
            e.mem.set_u32(arr + 4, 0);
            e.mem.set_u32(this + 0x10, arr);
            e.mem.set_u16(this + 0x16, n as u16);
            e.mem.set_u16(this + 0x18, n as u16);
            let calls = Rc::clone(&dtor_calls_setup);
            e.register_double(0x00c6_56b0, move |_, _| {
                calls.set(calls.get() + 1);
                Ret::default()
            });
            e.register(0x00aa_10f0, |_, _| Ret::default());
            e.register(0x00a7_b300, |_, _| Ret::default());
            e.register(0x00aa_4060, |_, _| Ret::default());
            vec![this]
        })
        .run()
        .assert_same();
    assert!(dtor_calls.get() > 0);

    let load_calls = Rc::new(Cell::new(0u32));
    let load_calls_setup = Rc::clone(&load_calls);
    Diff::new(entry!(
        0x00c6_5040,
        g4b::bs_attach_points_load_binary(Ptr, Ptr)
    ))
    .g4b()
    .local_at(0x00a2_6df0, 1, 4)
    .local_at(0x00a6_4df0, 1, 4)
    .local_at(0x00c6_5490, 1, 4)
    .local_at(0x00c6_5490, 2, 4)
    .inputs(&[Input::Of(&[0, 2])])
    .setup(move |e, c| {
        e.map(0x0109_b000, 0x1000);
        e.mem.set_u32(0x0109_b220, 0x8888_0000);
        let n = c.word(0);
        let this = alloc_sentinel(e, 0x30);
        let stream = alloc_sentinel(e, 0x280);
        e.register(0x00a7_b4a0, |_, _| Ret::default());
        e.register_double(0x00a2_6df0, move |e, a| {
            e.mem.set_u32(a[1], n);
            Ret::default()
        });
        e.register(0x00c4_c920, |_, _| Ret::default());
        let calls = Rc::clone(&load_calls_setup);
        e.register_double(0x00a6_4df0, move |e, a| {
            let s = e.mem.alloc(0x10) + 8;
            e.mem.set_u32(s - 8, 3);
            e.mem.set_u32(a[1], s);
            calls.set(calls.get() + 1);
            Ret::default()
        });
        e.register(0x00c6_5490, |_, _| Ret::default());
        e.register(0x00fd_f1c4, |e, a| {
            let v = e.mem.u32(a[0]).wrapping_sub(1);
            e.mem.set_u32(a[0], v);
            ret(v)
        });
        vec![this, stream]
    })
    .run()
    .assert_same();
    assert!(load_calls.get() > 0);

    Diff::new(entry!(0x00c6_5530, g4b::fn_00c65530()))
        .g4b()
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            for page in [0x010c_3000, 0x011f_6000, 0x0120_4000] {
                e.map(page, 0x1000);
            }
            e.mem.write(0x010c_3a18, b"BSAttachPoints\0");
            let ok = c.word(0) != 0;
            e.register_double(0x00aa_3e40, move |e, a| {
                if ok {
                    ret(e.mem.alloc(a[1].max(0x10)))
                } else {
                    ret(0)
                }
            });
            e.register(0x00a5_b690, |_, _| ret(0x5555_0008));
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c6_55d0, g4b::fn_00c655d0()))
        .g4b()
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            for page in [0x0109_b000, 0x011f_6000, 0x0120_4000] {
                e.map(page, 0x1000);
            }
            e.mem.set_u32(0x0109_b220, 0x9999_0000);
            if c.word(0) != 0 {
                let holder = e.mem.alloc(0x10);
                let s = e.mem.alloc(0x10) + 8;
                e.mem.set_u32(s - 8, 2);
                e.mem.set_u32(holder, s);
                e.mem.set_u32(0x0120_43ec, holder);
            } else {
                e.mem.set_u32(0x0120_43ec, 0);
            }
            e.register(0x00fd_f1c4, |e, a| {
                let v = e.mem.u32(a[0]).wrapping_sub(1);
                e.mem.set_u32(a[0], v);
                ret(v)
            });
            e.register(0x00aa_4060, |_, _| Ret::default());
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn havok_ragdoll_copy_sort_and_keys() {
    Diff::new(entry!(0x00c7_f060, g4b::fn_00c7f060(Ptr, Ptr, Ptr, u32) -> Ptr))
        .g4b_float()
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            map_havok_constants(e);
            e.map(0x0109_b000, 0x1000);
            e.mem.set_u32(0x0109_b220, 0x8888_0000);
            let this = alloc_sentinel(e, 0x2c0);
            let with_ptrs = c.word(0) != 0;
            let (first, second) = if with_ptrs {
                let f = alloc_sentinel(e, 0x20);
                let s = alloc_sentinel(e, 0x20);
                let vt = make_vtable(e, &[(0x0c, 0x0390_0520)]);
                e.mem.set_u32(f, vt);
                e.mem.set_u32(s, vt);
                e.register(0x0390_0520, |_, a| ret(a[0] + 0x100));
                (f, s)
            } else {
                (0, 0)
            };
            e.register(0x00c7_d3b0, |e, a| {
                let buf = e.mem.alloc(0x10);
                e.mem.set_u32(a[2] + 4, buf);
                Ret::default()
            });
            e.register(0x00c7_e9a0, |_, _| Ret::default());
            e.register(0x00c7_5c00, |_, _| Ret::default());
            e.register(0x00c7_4060, |_, _| Ret::default());
            e.mem.set_u32(0x010c_4dc0, 0x00c7_4060);
            vec![this, first, second, 0x7777]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c7_f900, g4b::fn_00c7f900(u32, u32, u32)))
        .family_with_doubles(&DISPATCH)
        .family(&engine_typed::crt::CRT)
        .inputs(&[Input::Of(&[0, 1, 3]), Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            let arena = e.mem.alloc(0x80);
            for i in 0..12u32 {
                e.mem.set_u32(arena + 4 * i, 0x2000 + i * 0x11);
            }
            let (dst, src) = match c.word(1) {
                0 => (arena + 8, arena),
                1 => (arena, arena + 8),
                2 => (arena + 0x40, arena),
                _ => (arena, arena),
            };
            vec![dst, src, c.word(0)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c8_52c0, g4b::fn_00c852c0(u32, i32, i32, u32)))
        .g4b_float()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            let n = 6u32;
            let data = alloc_sentinel(e, n * 0x60);
            let vals: [f32; 6] = match c.word(0) {
                0 => [3.125, -1.625, 0.375, 2.8125, -0.1875, 1.0625],
                1 => [0.5, 0.5, -2.25, 4.75, 0.5, -2.25],
                2 => [9.25, 7.125, 5.375, 3.625, 1.875, -0.625],
                _ => [f32::from_bits(0x7f80_1234), -2.37, 0.19, 1.57, -0.61, 0.73],
            };
            for (i, &v) in vals.iter().enumerate() {
                let p = data + (i as u32) * 0x60;
                for w in 0..24u32 {
                    e.mem.set_u32(p + 4 * w, 0x100 * (i as u32) + w);
                }
                e.mem.set_f32(p + 0x10, v);
            }
            vec![data, 0, (n - 1), 0]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c9_0330, g4b::fn_00c90330()))
        .g4b()
        .run()
        .assert_same();
    Diff::new(entry!(0x00c9_0340, g4b::fn_00c90340()))
        .g4b()
        .run()
        .assert_same();

    let key_cases: &[([f32; 3], [f32; 3])] = &[
        ([1.375, -2.625, 0.3125], [1.375, -2.625, 0.3125]),
        ([1.375, -2.625, 0.3125], [1.376, -2.625, 0.3125]),
        ([1.375, -2.625, 0.3125], [1.375, -2.624, 0.3125]),
        ([1.375, -2.625, 0.3125], [1.375, -2.625, 0.313]),
        ([0.0, -0.0, 1.5], [-0.0, 0.0, 1.5]),
        ([f32::NAN, 1.0, 2.0], [f32::NAN, 1.0, 2.0]),
        (
            [1.31, -2.79, 0.47],
            [1.31, -2.79, f32::from_bits(0x7f80_1234)],
        ),
        (
            [1.31, f32::from_bits(0xff80_2345), 0.47],
            [1.31, -2.79, 0.47],
        ),
    ];
    {
        let compare_keys = |case_diff: Diff| {
            case_diff
                .g4b_float()
                .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]), Input::Flag])
                .setup(move |e, c| {
                    let (ka, kb) = key_cases[c.word(0) as usize];
                    let a = alloc_sentinel(e, 0x10);
                    let b = alloc_sentinel(e, 0x10);
                    for i in 0..3 {
                        e.mem.set_f32(a + 4 * (i as u32), ka[i]);
                        e.mem.set_f32(b + 4 * (i as u32), kb[i]);
                    }
                    vec![a, if c.word(1) == 0 { b } else { a }]
                })
        };
        Diff::new(entry!(0x00c9_a620, g4b::fn_00c9a620(Ptr, Ptr) -> bool))
            .with(compare_keys)
            .run()
            .assert_same();
        Diff::new(entry!(0x00c9_a660, g4b::fn_00c9a660(Ptr, Ptr) -> bool))
            .with(compare_keys)
            .run()
            .assert_same();
    }

    Diff::new(entry!(0x00c9_a6c0, g4b::fn_00c9a6c0(Ptr)))
        .g4b_float()
        .setup(|e, _| {
            map_havok_constants(e);
            vec![alloc_sentinel(e, 0x10)]
        })
        .run()
        .assert_same();
}

#[test]
fn havok_character_poses_and_constraints() {
    let state_1c_calls = Rc::new(Cell::new(0u32));
    let state_18_calls = Rc::new(Cell::new(0u32));
    let c1c_setup = Rc::clone(&state_1c_calls);
    let c18_setup = Rc::clone(&state_18_calls);
    Diff::new(entry!(0x00ca_96a0, g4b::fn_00ca96a0(Ptr, Ptr, Ptr)))
        .g4b_float()
        .inputs(&[Input::Flag, Input::Flag, Input::Of(&[0, 1, 2])])
        .setup(move |e, c| {
            let this = alloc_sentinel(e, 0x30);
            let input = alloc_sentinel(e, 0xc0);
            let output = alloc_sentinel(e, 0x20);
            let state = alloc_sentinel(e, 0x10);
            let vt = make_vtable(e, &[(0x18, 0x0390_0530), (0x1c, 0x0390_0534)]);
            e.mem.set_u32(state, vt);
            let mode = c.word(2);
            let c1c = Rc::clone(&c1c_setup);
            e.register_double(0x0390_0534, move |e, a| {
                c1c.set(c1c.get() + 1);
                // Slot +0x1c sets desired output velocity (non-dyadic asymmetric values)
                let out = a[3];
                let scale = if mode == 2 { 15.73f32 } else { 2.31f32 };
                e.mem.set_f32(out, scale);
                e.mem.set_f32(out + 4, -1.61);
                e.mem.set_f32(out + 8, 0.89);
                e.mem.set_f32(out + 0xc, 0.0);
                Ret::default()
            });
            let c18 = Rc::clone(&c18_setup);
            e.register_double(0x0390_0530, move |e, a| {
                c18.set(c18.get() + 1);
                let out = a[3];
                e.mem.set_f32(out, e.mem.f32(out) + 0.13);
                Ret::default()
            });
            e.register_double(0x00cb_c510, move |_, _| ret(state));
            e.mem.set_u32(this + 0x0c, 0x5555);
            let cur_state = if mode == 1 { 1 } else { 2 };
            e.mem.set_u32(this + 0x10, cur_state);
            e.mem
                .set_u32(this + 0x14, if c.word(0) != 0 { cur_state } else { 9 });
            e.mem.set_u8(this + 0x18, c.word(1) as u8);
            e.mem
                .set_f32(this + 0x1c, if mode == 0 { 125.37 } else { 5.23 });
            e.mem.set_f32(this + 0x20, 4.13);
            e.mem.set_f32(this + 0x24, 0.73);
            e.mem.set_f32(input + 0x88, 0.033333335);
            e.mem.set_f32(input + 0x8c, 29.97);
            e.mem.set_f32(input + 0xa0, 1.13);
            e.mem.set_f32(input + 0xa4, -0.63);
            e.mem.set_f32(input + 0xa8, 0.41);
            e.mem.set_f32(input + 0xac, 0.0);
            vec![this, input, output]
        })
        .run()
        .assert_same();
    assert!(state_1c_calls.get() > 0 && state_18_calls.get() > 0);

    let activate_calls = Rc::new(Cell::new(0u32));
    let activate_setup = Rc::clone(&activate_calls);
    Diff::new(entry!(0x00cb_b150, g4b::fn_00cbb150(Ptr, Ptr)))
        .g4b_float()
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2])])
        .setup(move |e, c| {
            map_havok_constants(e);
            let this = alloc_sentinel(e, 0x50);
            let vec_p = alloc_sentinel(e, 0x10);
            let body = if c.word(1) == 0 {
                0
            } else {
                let b = alloc_sentinel(e, 0x10);
                e.mem.set_u32(b + 8, u32::from(c.word(1) == 2));
                b
            };
            e.mem.set_u32(this + 0x18, body);
            let stored = [1.375f32, -2.625, 0.3125, 0.0];
            let incoming = match c.word(0) {
                0 => [1.375, -2.625, 0.3125, 0.0],
                1 => [1.3755, -2.625, 0.3125, 9.5],
                _ => [1.375, -2.61, 0.3125, 0.0],
            };
            for i in 0..4u32 {
                e.mem.set_f32(this + 0x30 + 4 * i, stored[i as usize]);
                e.mem.set_f32(vec_p + 4 * i, incoming[i as usize]);
            }
            let act = Rc::clone(&activate_setup);
            e.register_double(0x00c9_c1d0, move |_, _| {
                act.set(act.get() + 1);
                Ret::default()
            });
            vec![this, vec_p]
        })
        .run()
        .assert_same();
    assert!(activate_calls.get() > 0);

    Diff::new(entry!(0x00cc_1190, g4b::fn_00cc1190(Ptr, Ptr)))
        .g4b()
        .local_at(0x00d0_8260, 1, 12)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            let first = alloc_sentinel(e, 0x30);
            let second = alloc_sentinel(e, 0x10);
            let table = e.mem.alloc(0x2000);
            e.mem.set_u32(second, table);
            e.mem.set_u32(table + 1 * 0x50 + 0x16c8, 0x0390_0540);
            e.register(0x0390_0540, |_, _| Ret::default());
            let mode = c.word(0);
            let e0 = alloc_sentinel(e, 0x40);
            let obj_a = alloc_sentinel(e, 0x120);
            let obj_b = alloc_sentinel(e, 0x120);
            e.mem.set_u8(obj_a + 0x10, 0x10);
            e.mem.set_u8(obj_b + 0x10, 0x10);
            e.mem
                .set_u8(obj_a + 0x10 + 0xe8, if mode == 1 { 5 } else { 2 });
            e.mem.set_u32(obj_a + 0x10 + 0xcc, 0xaaaa);
            e.mem.set_u32(obj_b + 0x10 + 0xcc, 0xbbbb);
            e.mem.set_u8(e0, if mode == 1 { 4 } else { 2 });
            e.mem.set_u8(e0 + 1, 1);
            e.mem.set_u32(e0 + 8, 0x1234);
            e.mem.set_u32(e0 + 0x10, obj_a);
            e.mem.set_u32(e0 + 0x14, obj_b);
            let arr_buf = e.mem.alloc(0x10);
            e.mem.set_u32(arr_buf, e0);
            e.register_double(0x00d0_8260, move |e, a| {
                e.mem.set_u32(a[1], arr_buf);
                e.mem.set_u32(a[1] + 4, if mode == 0 { 0 } else { 1 });
                e.mem
                    .set_u32(a[1] + 8, if mode == 2 { 0x8000_0001 } else { 4 });
                Ret::default()
            });
            let router = alloc_sentinel(e, 0x20);
            let alloc_obj = alloc_sentinel(e, 0x10);
            let vt = make_vtable(e, &[(0x10, 0x0390_0544)]);
            e.mem.set_u32(alloc_obj, vt);
            e.mem.set_u32(router + 0x10, alloc_obj);
            e.register(0x0390_0544, |_, _| Ret::default());
            e.register_double(0x00c8_5750, move |_, _| ret(router));
            vec![first, second]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00cc_1360, g4b::bhk_pose_array_matches_skeleton(Ptr, Ptr) -> bool))
        .g4b()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            let this = alloc_sentinel(e, 0x20);
            let skel = alloc_sentinel(e, 0x30);
            let n0 = e.mem.alloc(0x10);
            let n1 = e.mem.alloc(0x10);
            let n2 = e.mem.alloc(0x10);
            e.mem.write(n0, b"Pelvis\0");
            e.mem.write(n1, b"Spine\0");
            e.mem.write(n2, b"Head\0");
            let pnames = e.mem.alloc(8);
            e.mem.set_u32(pnames, n0);
            e.mem.set_u32(pnames + 4, n1);
            e.mem.set_u32(this + 8, 2);
            e.mem.set_u32(this + 0xc, pnames);
            let sbones = e.mem.alloc(0x18);
            e.mem.set_u32(sbones, n1 | 1);
            e.mem
                .set_u32(sbones + 8, if c.word(0) == 2 { n2 } else { n0 });
            e.mem.set_u32(skel + 0x18, sbones);
            e.mem
                .set_u32(skel + 0x1c, if c.word(0) == 0 { 0 } else { 2 });
            vec![this, skel]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00cc_1420,
        g4b::bhk_pose_array_copy_pose(Ptr, Ptr, Ptr, u32)
    ))
    .g4b()
    .inputs(&[Input::Of(&[0, 2])])
    .setup(|e, c| {
        let this = alloc_sentinel(e, 0x20);
        let skel = alloc_sentinel(e, 0x30);
        let out = alloc_sentinel(e, 0x90);
        let n0 = e.mem.alloc(0x10);
        let n1 = e.mem.alloc(0x10);
        let n2 = e.mem.alloc(0x10);
        e.mem.write(n0, b"Pelvis\0");
        e.mem.write(n1, b"Spine\0");
        e.mem.write(n2, b"Missing\0");
        let pnames = e.mem.alloc(8);
        e.mem.set_u32(pnames, n0);
        e.mem.set_u32(pnames + 4, n1);
        e.mem.set_u32(this + 8, 2);
        e.mem.set_u32(this + 0xc, pnames);
        let xforms = e.mem.alloc(0x60);
        for i in 0..24u32 {
            e.mem.set_u32(xforms + 4 * i, 0x3000 + i);
        }
        let pose = alloc_sentinel(e, 0x10);
        e.mem.set_u32(pose, 2);
        e.mem.set_u32(pose + 4, xforms);
        let poses = e.mem.alloc(4);
        e.mem.set_u32(poses, pose);
        e.mem.set_u32(this + 0x10, 1);
        e.mem.set_u32(this + 0x14, poses);
        let sbones = e.mem.alloc(0x18);
        e.mem.set_u32(sbones, n1 | 1);
        e.mem.set_u32(sbones + 8, n2);
        e.mem.set_u32(skel + 0x18, sbones);
        e.mem.set_u32(skel + 0x1c, c.word(0));
        vec![this, out, skel, 0]
    })
    .run()
    .assert_same();

    let name_calls = Rc::new(Cell::new(0u32));
    let name_calls_setup = Rc::clone(&name_calls);
    let transform_calls = Rc::new(Cell::new(0u32));
    let transform_calls_setup = Rc::clone(&transform_calls);
    Diff::new(entry!(
        0x00cc_1610,
        g4b::bhk_pose_array_save_binary(Ptr, Ptr)
    ))
    .g4b()
    .local_at(0x0390_0550, 3, 4)
    .inputs(&[Input::Of(&[0, 2])])
    .setup(move |e, c| {
        let this = alloc_sentinel(e, 0x20);
        let stream = alloc_sentinel(e, 0x280);
        let binary = alloc_sentinel(e, 0x20);
        e.mem.set_u32(binary + 4, 0);
        e.mem.set_u32(binary + 0xc, 0x0390_0550);
        e.mem.set_u32(stream + 0x250, binary);
        let n = c.word(0);
        let names = e.mem.alloc(8);
        e.mem.set_u32(names, 0x1111);
        e.mem.set_u32(names + 4, 0x2222);
        e.mem.set_u32(this + 8, n);
        e.mem.set_u32(this + 0xc, names);
        let pose = alloc_sentinel(e, 0x10);
        e.mem.set_u32(pose, n);
        let transforms = alloc_sentinel(e, 0x60);
        e.mem.set_u32(pose + 4, transforms);
        let poses = e.mem.alloc(8);
        e.mem.set_u32(poses, pose);
        e.mem.set_u32(poses + 4, pose);
        e.mem.set_u32(this + 0x10, if n > 0 { 1 } else { 0 });
        e.mem.set_u32(this + 0x14, poses);
        e.register(0x0390_0550, |_, a| ret(a[2]));
        e.register(0x00a8_9af0, |_, _| Ret::default());
        let calls = Rc::clone(&name_calls_setup);
        e.register_double(0x00a6_41f0, move |_, _| {
            calls.set(calls.get() + 1);
            Ret::default()
        });
        let calls = Rc::clone(&transform_calls_setup);
        e.register_double(0x00cf_09a0, move |_, _| {
            calls.set(calls.get() + 1);
            Ret::default()
        });
        vec![this, stream]
    })
    .run()
    .assert_same();
    assert!(transform_calls.get() >= 2);
    assert!(name_calls.get() >= 2);

    Diff::new(entry!(0x00cf_08c0, g4b::fn_00cf08c0(Ptr, Ptr) -> bool))
        .g4b_float()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            map_havok_constants(e);
            let a = alloc_sentinel(e, 0x10);
            let b = alloc_sentinel(e, 0x10);
            let da = e.mem.alloc(0x20);
            let db = e.mem.alloc(0x20);
            let v0 = [1.375f32, -2.625, 0.3125, 4.1875];
            let v1 = [1.3755f32, -2.6248, 0.3125, 4.1875];
            let v2 = [1.375f32, -2.5, 0.3125, 4.1875];
            for i in 0..4u32 {
                e.mem.set_f32(da + 4 * i, v0[i as usize]);
                e.mem.set_f32(da + 0x10 + 4 * i, v0[i as usize]);
                e.mem.set_f32(db + 4 * i, v1[i as usize]);
                e.mem.set_f32(
                    db + 0x10 + 4 * i,
                    if c.word(0) == 3 {
                        v2[i as usize]
                    } else {
                        v1[i as usize]
                    },
                );
            }
            e.mem.set_u32(a, da);
            e.mem.set_u32(b, db);
            match c.word(0) {
                0 => {
                    e.mem.set_u32(a + 4, 0);
                    e.mem.set_u32(b + 4, 0);
                }
                1 => {
                    e.mem.set_u32(a + 4, 2);
                    e.mem.set_u32(b + 4, 1);
                }
                _ => {
                    e.mem.set_u32(a + 4, 2);
                    e.mem.set_u32(b + 4, 2);
                }
            }
            vec![a, b]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00d4_dfc0, g4b::fn_00d4dfc0(Ptr, u32) -> Ptr))
        .g4b()
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let this = alloc_sentinel(e, 0x30);
            e.mem.set_u32(this + 0x14, 0x7777);
            e.register(0x00d2_1ce0, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                Ret::default()
            });
            vec![this, c.word(0)]
        })
        .run()
        .assert_same();

    let axes: &[[f32; 4]] = &[
        [0.3125, -1.375, 2.625, 0.0],
        [2.625, 0.3125, -1.375, 0.0],
        [-1.375, 2.625, 0.1875, 0.0],
        [0.0, 0.0, 0.0, 0.0],
        [f32::from_bits(0x7f80_1234), -1.375, 2.625, 0.0],
        [2.625, f32::INFINITY, -1.375, 0.0],
        [-1.375, 2.625, f32::from_bits(0xff80_1234), 0.0],
    ];
    Diff::new(entry!(0x00d5_3060, g4b::fn_00d53060(Ptr, Ptr, Ptr, Ptr) -> u32))
        .g4b_float()
        .local_at(0x004b_4ab0, 2, 0x10)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
        .setup(move |e, c| {
            map_havok_constants(e);
            let this = alloc_sentinel(e, 0x90);
            let first = alloc_sentinel(e, 0x40);
            let second = alloc_sentinel(e, 0x40);
            let axis = alloc_sentinel(e, 0x10);
            let ax = axes[c.word(0) as usize];
            for i in 0..4u32 {
                e.mem.set_f32(axis + 4 * i, ax[i as usize]);
            }
            e.register(0x004b_4ab0, |e, a| {
                let bytes = e.mem.bytes(a[2], 0x10);
                e.mem.write(a[0], &bytes);
                ret(a[0])
            });
            vec![this, first, second, axis]
        })
        .run()
        .assert_same();
}
