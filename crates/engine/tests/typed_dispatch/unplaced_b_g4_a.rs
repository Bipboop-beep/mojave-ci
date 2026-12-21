//! Differential tests for `unplaced-b-016` (37 native functions in `dispatch::unplaced_b_g4_a`).

use super::configure::Configure;

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::dispatch::{unplaced_b_g4_a as g4a, DISPATCH};
use std::cell::Cell;
use std::rc::Rc;

const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
const SENTINEL: u32 = 0x6b6b_6b6b;

const EXTERNAL_DOUBLES: &[u32] = &[
    0x0040_1030,
    0x0044_a4c0,
    0x0044_a580,
    0x0044_a730,
    0x00aa_13e0,
    0x00aa_aa80,
    0x00ac_3df0,
    0x00ac_3fe0,
    0x00ac_ac40,
    0x00ac_ed20,
    0x00ad_3000,
    0x00ad_3150,
    0x00a5_9d30,
    0x00b0_53e0,
    0x00b0_dce0,
    0x00b0_ddc0,
    0x00b0_df00,
    0x00b0_e7f0,
    0x00b0_ea80,
    0x00b0_eca0,
    0x00b1_0430,
    0x00b1_7fd0,
    0x00b1_81b0,
    0x00b2_7060,
    0x00b2_7660,
    0x00b2_76f0,
    0x00b2_9fd0,
    0x00b2_ac80,
    0x00b2_e810,
    0x00b2_e9c0,
    0x00b3_73c0,
    0x00b3_7a00,
    0x00b5_5560,
    0x00b7_04c0,
    0x00b7_1360,
    0x00b7_1a10,
    0x00b7_9b00,
    0x00b7_e330,
    0x00bb_b840,
    0x00be_0f10,
    0x00be_22b0,
    0x00be_39e0,
    0x00be_7420,
    0x00be_78e0,
    0x00be_7f40,
    0x00be_8960,
    0x00be_8fb0,
    0x00be_9920,
    0x00be_a040,
    0x00be_ac70,
    0x00be_b070,
    0x00be_b830,
    0x00be_bd20,
    0x00bf_0720,
    0x00bf_66c0,
    0x00bf_8f70,
    0x00bf_96b0,
    0x00bf_bf60,
    0x00bf_c860,
    0x00c0_0be0,
    0x00c0_1020,
    0x00c0_17c0,
    0x00c0_1c20,
    0x00c0_1f60,
    0x00c0_2340,
    0x00c0_2ce0,
    0x00c0_2f70,
    0x00c4_ed40,
    0x00c4_edf0,
    0x00c6_63d0,
    0x00e7_6700,
    0x00e7_de90,
    0x00e7_f430,
    0x00e7_f5d0,
    0x00e8_0190,
    0x00e8_04d0,
    0x00ec_6130,
    0x00ec_61c0,
    0x00ec_65a6,
    0x00ec_6bd2,
    0x00ec_7f1e,
    0x00ec_8a19,
    0x00ec_a7f4,
];

trait G4ADiff {
    fn g4a(self) -> Diff;
    fn g4a_float(self) -> Diff;
}

impl G4ADiff for Diff {
    fn g4a(self) -> Diff {
        self.family_with_doubles(&DISPATCH)
            .goes_by_address(EXTERNAL_DOUBLES)
            .max_calls(4000)
    }

    fn g4a_float(self) -> Diff {
        self.g4a().control_words(ROUNDING_BY_THREAD)
    }
}

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn fill_words(e: &mut Engine, base: u32, bytes: u32) {
    let mut off = 0;
    while off < bytes {
        e.mem.set_u32(base + off, SENTINEL);
        off += 4;
    }
}

fn alloc_sentinel(e: &mut Engine, bytes: u32) -> u32 {
    let p = e.mem.alloc(bytes);
    fill_words(e, p, bytes);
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
}

fn install_critsec(e: &mut Engine) {
    e.register(0x00fd_f05c, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], n);
        Ret::default()
    });
    e.register(0x00fd_f100, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], n);
        Ret::default()
    });
}

fn make_vtable(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
    let vt = e.mem.alloc(0x180);
    for &(off, addr) in slots {
        e.mem.set_u32(vt + off, addr);
    }
    vt
}

#[test]
fn heap_stubs_and_bitmasks() {
    Diff::new(entry!(0x00aa_9d00, g4a::fn_00aa9d00(u32)))
        .g4a()
        .inputs(&[Input::Of(&[0, 0x1234_5678])])
        .run()
        .assert_same();
    Diff::new(entry!(0x00aa_9d10, g4a::fn_00aa9d10(u32)))
        .g4a()
        .inputs(&[Input::Of(&[0, 0x2345_6789])])
        .run()
        .assert_same();
    Diff::new(entry!(0x00aa_9d20, g4a::fn_00aa9d20(u32, u32)))
        .g4a()
        .inputs(&[Input::Of(&[0, 0x1111]), Input::Of(&[0, 0x2222])])
        .run()
        .assert_same();
    Diff::new(entry!(0x00aa_a0d0, g4a::fn_00aaa0d0(u32, u32)))
        .g4a()
        .inputs(&[Input::Of(&[0, 0x3333]), Input::Of(&[0, 0x4444])])
        .run()
        .assert_same();

    let sizes: &[u32] = &[0x10, 0x100, 0x800, 0x1000, 0x1010, 0x8000];
    Diff::new(entry!(0x00aa_9ef0, g4a::fn_00aa9ef0(Ptr, i32)))
        .g4a()
        .inputs(&[Input::Of(sizes)])
        .setup(|e, c| {
            let heap = e.mem.alloc(0x2100);
            e.mem.set_u32(heap + 0x8, 0x10);
            e.mem.set_u32(heap + 0x2058, 5);
            vec![heap, c.word(0)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00aa_9f50, g4a::fn_00aa9f50(Ptr, i32)))
        .g4a()
        .inputs(&[Input::Of(sizes)])
        .setup(|e, c| {
            let heap = e.mem.alloc(0x2100);
            e.mem.set_u32(heap + 0x8, 0x10);
            for i in 0..16u32 {
                e.mem.set_u32(heap + 0x2058 + 8 * i, 10);
            }
            vec![heap, c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn heap_free_list_and_walk() {
    Diff::new(entry!(0x00aa_9d30, g4a::fn_00aa9d30(Ptr, Ptr)))
        .g4a()
        .inputs(&[Input::Flag, Input::Of(&[0x40, 0x5000])])
        .setup(|e, c| {
            let heap = e.mem.alloc(0x2100);
            e.mem.set_u32(heap + 0x8, 0x10);
            e.mem.set_u32(heap + 0x40, 3);
            let blk = alloc_sentinel(e, 0x20);
            let sz = c.word(1);
            e.mem.set_u32(blk + 4, sz);
            let list = if sz >= 0x4010 {
                heap + 0x2048
            } else {
                heap + 0x44 + ((sz / 0x10) - 1) * 8
            };
            if c.word(0) != 0 {
                let existing = alloc_sentinel(e, 0x20);
                e.mem.set_u32(existing + 8, 0);
                e.mem.set_u32(existing + 0xc, 0);
                e.mem.set_u32(list, existing);
                e.mem.set_u32(list + 4, existing);
            }
            vec![heap, blk]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00aa_9e50, g4a::fn_00aa9e50(Ptr, Ptr, Ptr)))
        .g4a()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            let heap = e.mem.alloc(0x2100);
            e.mem.set_u32(heap + 0x8, 0x10);
            e.mem.set_u32(heap + 0x40, 5);
            for i in 0..16u32 {
                e.mem.set_u32(heap + 0x2058 + 8 * i, 5);
            }
            let list = e.mem.alloc(0x10);
            let a = alloc_sentinel(e, 0x20);
            let b = alloc_sentinel(e, 0x20);
            let d = alloc_sentinel(e, 0x20);
            for p in [a, b, d] {
                e.mem.set_u32(p + 4, 0x80 | 0x4000_0000);
                e.mem.set_u32(p + 8, 0);
                e.mem.set_u32(p + 0xc, 0);
            }
            let target = match c.word(0) {
                0 => {
                    e.mem.set_u32(list, a);
                    e.mem.set_u32(list + 4, a);
                    a
                }
                1 => {
                    e.mem.set_u32(list, a);
                    e.mem.set_u32(list + 4, b);
                    e.mem.set_u32(a + 0xc, b);
                    e.mem.set_u32(b + 8, a);
                    a
                }
                2 => {
                    e.mem.set_u32(list, a);
                    e.mem.set_u32(list + 4, d);
                    e.mem.set_u32(a + 0xc, b);
                    e.mem.set_u32(b + 8, a);
                    e.mem.set_u32(b + 0xc, d);
                    e.mem.set_u32(d + 8, b);
                    b
                }
                _ => {
                    e.mem.set_u32(list, a);
                    e.mem.set_u32(list + 4, b);
                    e.mem.set_u32(a + 0xc, b);
                    e.mem.set_u32(b + 8, a);
                    b
                }
            };
            vec![heap, list, target]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00aa_a660, g4a::fn_00aaa660(Ptr, Ptr)))
        .g4a()
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let heap = e.mem.alloc(0x2100);
            e.mem.set_u32(heap + 0x8, 0x10);
            e.mem.set_u32(heap + 0x40, 2);
            let blk = alloc_sentinel(e, 0x20);
            let sz = if c.word(0) != 0 { 0x40u32 } else { 0x5000 };
            e.mem.set_u32(blk + 4, sz | 0x4000_0000);
            e.mem.set_u32(blk + 8, 0);
            e.mem.set_u32(blk + 0xc, 0);
            let list = if sz >= 0x4010 {
                heap + 0x2048
            } else {
                heap + 0x44 + ((sz / 0x10) - 1) * 8
            };
            e.mem.set_u32(list, blk);
            e.mem.set_u32(list + 4, blk);
            vec![heap, blk]
        })
        .run()
        .assert_same();

    let visits = Rc::new(Cell::new(0u32));
    let visits_setup = Rc::clone(&visits);
    Diff::new(entry!(0x00aa_9fb0, g4a::fn_00aa9fb0(u32)))
        .g4a()
        .inputs(&[Input::Flag])
        .setup(move |e, c| {
            install_critsec(e);
            let heap = e.mem.alloc(0x2100);
            let calls = Rc::clone(&visits_setup);
            e.register_double(0x00aa_a0d0, move |_, _| {
                calls.set(calls.get() + 1);
                Ret::default()
            });
            if c.word(0) != 0 {
                let b1 = alloc_sentinel(e, 0x20);
                let b2 = alloc_sentinel(e, 0x20);
                e.mem.set_u32(b1 + 0xc, b2);
                e.mem.set_u32(b2 + 0xc, 0);
                let slot = e.mem.alloc(4);
                e.mem.set_u32(slot, b1);
                e.mem.set_u32(heap + 0x2058, 1);
                e.mem.set_u32(heap + 0x205c, slot);
                e.mem.set_u32(heap + 0x44, b2);
                e.mem.set_u32(heap + 0x2048, b2);
                let tail = alloc_sentinel(e, 0x10);
                e.mem.set_u32(tail, 0);
                e.mem.set_u32(heap + 0x3c, tail);
            }
            vec![heap]
        })
        .run()
        .assert_same();
    assert!(visits.get() >= 4);

    Diff::new(entry!(0x00aa_a310, g4a::fn_00aaa310(u32, u32) -> u32))
        .g4a()
        .local_at(0x0390_0104, 1, 8)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            install_critsec(e);
            let heap = e.mem.alloc(0x2100);
            e.mem.set_u32(heap + 0x8, 0x10);
            let b1 = alloc_sentinel(e, 0x20);
            let b2 = alloc_sentinel(e, 0x20);
            e.mem.set_u32(b1 + 0xc, b2);
            e.mem.set_u32(b2 + 0xc, 0);
            e.mem.set_u32(heap + 0x44, b1);
            e.mem.set_u32(heap + 0x2048, b2);
            let stream = if c.word(0) == 0 {
                0
            } else {
                let s = alloc_sentinel(e, 0x40);
                let vt = make_vtable(e, &[(8, 0x0390_0104)]);
                e.mem.set_u32(s, vt);
                e.register(0x0390_0104, |_, a| ret(a[2]));
                s
            };
            vec![heap, stream]
        })
        .run()
        .assert_same();
}

#[test]
fn control_file_and_string_ranges() {
    Diff::new(entry!(0x00aa_a730, g4a::fn_00aaa730(u32) -> bool))
        .g4a()
        .local_at(0x0044_a4c0, 0, 0x1c)
        .local_at(0x00ac_3df0, 0, 0x44)
        .local_at(0x00ac_3fe0, 0, 0x44)
        .local_at(0x00aa_aa80, 0, 0x44)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            e.map(0x010a_2000, 0x1000);
            e.mem.write(0x010a_2c10, b"FRCTL001\0");
            let match_ok = c.word(0) != 0;
            e.register(0x0044_a4c0, |e, a| {
                e.mem.set_u32(a[0] + 4, a[1]);
                ret(a[0])
            });
            e.register(0x00ac_3df0, |e, a| {
                e.mem.set_u32(a[0], 1);
                ret(a[0])
            });
            e.register_double(0x00ac_3fe0, move |_, _| ret(u32::from(match_ok)));
            e.register(0x00aa_aa80, |_, _| Ret::default());
            let path = e.mem.alloc(0x20);
            e.mem.write(path, b"test.ctl\0");
            vec![path]
        })
        .run()
        .assert_same();

    let calls = Rc::new(Cell::new(0u32));
    let c_clone = Rc::clone(&calls);
    Diff::new(entry!(0x00ad_5a80, g4a::fn_00ad5a80(u32, u32, u32, u32, u32, u32) -> u32))
        .g4a()
        .inputs(&[Input::Of(&[0, 1, 3])])
        .setup(move |e, c| {
            e.map(0x0101_7000, 0x1000);
            e.mem.set_u32(0x0101_73f0, 0xffff_ffff);
            let n = c.word(0);
            let src = alloc_sentinel(e, 0x1c * 4);
            let dst = alloc_sentinel(e, 0x1c * 4);
            let cnt = Rc::clone(&c_clone);
            e.register_double(0x0044_a580, move |e, a| {
                cnt.set(cnt.get() + 1);
                let v = e.mem.u32(a[1]);
                e.mem.set_u32(a[0], v ^ 0x1111);
                ret(a[0])
            });
            vec![src, src + n * 0x1c, dst, 0, 0, 0]
        })
        .run()
        .assert_same();
    assert!(calls.get() > 0);

    Diff::new(entry!(0x00ad_61e0, g4a::fn_00ad61e0(u32, u32) -> u32))
        .g4a()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
        .setup(|e, c| {
            e.map(0x0101_7000, 0x1000);
            e.mem.set_u32(0x0101_73f0, 0xffff_ffff);
            e.register(0x0044_a580, |e, a| {
                e.mem.set_u32(a[0], e.mem.u32(a[1]) + 1);
                ret(a[0])
            });
            e.register(0x0044_a730, |_, _| Ret::default());
            e.register(0x00ac_ac40, |e, a| {
                let first = e.mem.u32(a[0] + 0xc);
                e.mem.set_u32(a[0] + 0x10, first);
                Ret::default()
            });
            let case = c.word(0);
            e.register_double(0x00ad_68c0, move |_, a| {
                assert!(case < 6);
                let n = (a[1].wrapping_sub(a[0]) as i32 / 0x1c) as u32;
                ret(a[2].wrapping_add(n * 0x1c))
            });
            let dst = alloc_sentinel(e, 0x20);
            let src = alloc_sentinel(e, 0x20);
            e.register_double(0x0040_1030, move |e, _| {
                assert!(matches!(case, 4 | 6));
                // The allocation count must reflect the range after free.
                let first = e.mem.u32(src + 0xc);
                e.mem.set_u32(src + 0x10, first + 2 * 0x1c);
                Ret::default()
            });
            let failed = c.word(0) >= 6;
            e.register_double(0x00ac_ed20, move |e, a| {
                assert_eq!(a[1], if matches!(case, 4 | 6) { 2 } else { 3 });
                if failed {
                    return ret(0x100);
                }
                let buf = e.mem.alloc(a[1].max(1) * 0x1c);
                e.mem.set_u32(a[0] + 0xc, buf);
                e.mem.set_u32(a[0] + 0x10, buf);
                e.mem.set_u32(a[0] + 0x14, buf + a[1] * 0x1c);
                ret(1)
            });
            let d_buf = alloc_sentinel(e, 0x1c * 4);
            let s_buf = alloc_sentinel(e, 0x1c * 4);
            match c.word(0) {
                0 => return vec![dst, dst],
                1 => {
                    e.mem.set_u32(dst + 0xc, d_buf);
                    e.mem.set_u32(dst + 0x10, d_buf + 0x1c * 2);
                    e.mem.set_u32(dst + 0x14, d_buf + 0x1c * 3);
                    e.mem.set_u32(src + 0xc, 0);
                    e.mem.set_u32(src + 0x10, 0);
                    e.mem.set_u32(src + 0x14, 0);
                }
                2 => {
                    e.mem.set_u32(dst + 0xc, d_buf);
                    e.mem.set_u32(dst + 0x10, d_buf + 0x1c * 3);
                    e.mem.set_u32(dst + 0x14, d_buf + 0x1c * 4);
                    e.mem.set_u32(src + 0xc, s_buf);
                    e.mem.set_u32(src + 0x10, s_buf + 0x1c);
                    e.mem.set_u32(src + 0x14, s_buf + 0x1c);
                }
                3 => {
                    e.mem.set_u32(dst + 0xc, d_buf);
                    e.mem.set_u32(dst + 0x10, d_buf + 0x1c);
                    e.mem.set_u32(dst + 0x14, d_buf + 0x1c * 4);
                    e.mem.set_u32(src + 0xc, s_buf);
                    e.mem.set_u32(src + 0x10, s_buf + 0x1c * 3);
                    e.mem.set_u32(src + 0x14, s_buf + 0x1c * 3);
                }
                _ => {
                    e.mem.set_u32(dst + 0xc, d_buf);
                    e.mem.set_u32(dst + 0x10, d_buf + 0x1c);
                    e.mem.set_u32(dst + 0x14, d_buf + 0x1c);
                    e.mem.set_u32(src + 0xc, s_buf);
                    e.mem.set_u32(src + 0x10, s_buf + 0x1c * 3);
                    e.mem.set_u32(src + 0x14, s_buf + 0x1c * 3);
                }
            }
            if matches!(case, 5 | 7) {
                for off in [0xc, 0x10, 0x14] {
                    e.mem.set_u32(dst + off, 0);
                }
            }
            vec![dst, src]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00ad_6800, g4a::fn_00ad6800(u32, u32, u32, u32, u32, u32) -> u32))
        .g4a()
        .inputs(&[Input::Of(&[0, 1, 3])])
        .setup(|e, c| {
            e.map(0x0101_7000, 0x1000);
            e.mem.set_u32(0x0101_73f0, 0xffff_ffff);
            let n = c.word(0);
            let src = alloc_sentinel(e, 0x38 * 4);
            let dst = alloc_sentinel(e, 0x38 * 4);
            e.register(0x0044_a580, |e, a| {
                e.mem.set_u32(a[0], e.mem.u32(a[1]) ^ 0x2222);
                ret(a[0])
            });
            vec![src, src + n * 0x38, dst + n * 0x38, 0, 0, 0]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00ad_6d30, g4a::fn_00ad6d30(u32, u32, u32, u32, u32, u32) -> u32))
        .g4a()
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag])
        // A null destination skips the first copy, then advances by one element.
        .expect_stops(|c| c.word(0) == 2 && c.word(1) == 0)
        .setup(|e, c| {
            let src = alloc_sentinel(e, 0x38 * 3);
            let dst = if c.word(1) != 0 {
                alloc_sentinel(e, 0x38 * 3)
            } else {
                0
            };
            e.register(0x00ad_3000, |e, a| {
                e.mem.set_u32(a[0], e.mem.u32(a[1]));
                ret(a[0])
            });
            vec![src, src + c.word(0) * 0x38, dst, 0, 0, 0]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00ad_6e20, g4a::fn_00ad6e20(u32, u32, u32, u32, u32, u32) -> u32))
        .g4a()
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag])
        // A null destination skips the first copy, then advances by one element.
        .expect_stops(|c| c.word(0) == 2 && c.word(1) == 0)
        .setup(|e, c| {
            let src = alloc_sentinel(e, 0x18 * 3);
            let dst = if c.word(1) != 0 {
                alloc_sentinel(e, 0x18 * 3)
            } else {
                0
            };
            e.register(0x00ad_3150, |e, a| {
                e.mem.set_u32(a[0], e.mem.u32(a[1]));
                ret(a[0])
            });
            vec![src, src + c.word(0) * 0x18, dst, 0, 0, 0]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00ad_6f40, g4a::fn_00ad6f40(Ptr) -> Ptr))
        .g4a()
        .family(&engine_typed::bs_audio::BS_AUDIO)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            e.map(0x011f_6000, 0x1000);
            e.mem.set_u8(0x011f_6e00, c.word(0) as u8);
            e.register(0x00fd_f060, |_, _| ret(0x1234_5678));
            vec![alloc_sentinel(e, 0x60)]
        })
        .run()
        .assert_same();
}

#[test]
fn wildcards_and_system_files() {
    let pairs: &[(&[u8], &[u8])] = &[
        (b"hello.txt\0", b"hello.txt\0"),
        (b"HELLO.TXT\0", b"hello.*\0"),
        (b"abc\0", b"?b[a-d]\0"),
        (b"azc\0", b"?[^a-d]c\0"),
        (b"abc\0", b"a[bc\0"),
        (b"a-c\0", b"a[-c]c\0"),
        (b"a*b\0", b"a\\*b\0"),
        (b"foobarbaz\0", b"*bar*\0"),
        (b"foobar\0", b"foo*z\0"),
        (b"\0", b"***\0"),
    ];
    Diff::new(entry!(0x00af_3c40, g4a::fn_00af3c40(Ptr, Ptr) -> i32))
        .g4a()
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9]),
            Input::Of(&[0, 1]),
        ])
        .setup(move |e, c| {
            e.map(0x011f_8000, 0x1000);
            e.mem.set_u32(0x011f_804c, c.word(1));
            e.register(0x00ec_a7f4, |_, a| {
                ret(u32::from((a[0] as u8).to_ascii_uppercase()))
            });
            let (s, p) = pairs[c.word(0) as usize];
            let sb = e.mem.alloc(0x40);
            let pb = e.mem.alloc(0x40);
            e.mem.write(sb, s);
            e.mem.write(pb, p);
            vec![sb, pb]
        })
        .run()
        .assert_same();

    let samples: &[&[u8]] = &[
        b"plain.nif\0",
        b"a*b\0",
        b"a?b\0",
        b"a[b]\0",
        b"a^b\0",
        b"a\\*b\0",
        b"\0",
    ];
    Diff::new(entry!(0x00af_3fd0, g4a::fn_00af3fd0(Ptr) -> bool))
        .g4a()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
        .setup(move |e, c| {
            let b = e.mem.alloc(0x20);
            e.mem.write(b, samples[c.word(0) as usize]);
            vec![b]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00af_e830, g4a::fn_00afe830(u32, u32, u32)))
        .family_with_doubles(&DISPATCH)
        .family_with_doubles(&engine_typed::crt::CRT)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            e.register(0x00ed_5c8d, |_, _| ret(0));
            e.map(0x010a_4000, 0x1000);
            e.mem.write(0x010a_46c4, b"..\\\0");
            e.mem.write(0x010a_46c8, b"\\\0");
            e.mem.write(0x010a_46be, b"\0");
            let base = e.mem.alloc(0x104);
            let rel = e.mem.alloc(0x104);
            let out = alloc_sentinel(e, 0x104);
            match c.word(0) {
                0 => {
                    e.mem.write(base, b"C:\\Game\\Data\\Shaders\\\0");
                    e.mem.write(rel, b"..\\Common\\fog.hlsl\0");
                }
                1 => {
                    e.mem.write(base, b"C:\\Game\\Data\\Shaders\0");
                    e.mem.write(rel, b"..\\..\\Root\\base.h\0");
                }
                2 => {
                    e.mem.write(base, b"Data\\Shaders\\\0");
                    e.mem.write(rel, b"local.hlsl\0");
                }
                _ => {
                    e.mem.write(base, b"\0");
                    e.mem.write(rel, b"top.hlsl\0");
                }
            }
            vec![base, rel, out]
        })
        .run()
        .assert_same();

    let open_calls = Rc::new(Cell::new(0u32));
    let open_calls_setup = Rc::clone(&open_calls);
    Diff::new(entry!(0x00af_eac0, g4a::fn_00afeac0(Ptr, Ptr) -> u32))
        .g4a()
        .local_at(0x00af_eef0, 4, 8)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0, 1, 2, 3, 4, 5]),
            Input::Flag,
        ])
        .setup(move |e, c| {
            let file = alloc_sentinel(e, 0x30);
            e.mem.set_u32(file, 0);
            e.mem.set_u32(file + 4, c.word(0));
            e.mem.set_u32(file + 8, c.word(1));
            e.mem.set_u8(file + 0xc, c.word(2) as u8);
            e.mem.set_u32(file + 0x10, 0xffff_ffff);
            let mode = c.word(1);
            let retry = c.word(0) == 1 && mode == 1;
            let attempt = Cell::new(0u32);
            let calls = Rc::clone(&open_calls_setup);
            e.register_double(0x00fd_f088, move |_, _| {
                calls.set(calls.get() + 1);
                let n = attempt.get();
                attempt.set(n + 1);
                if mode == 2 || (retry && n == 0) {
                    ret(0xffff_ffff)
                } else {
                    ret(0x420)
                }
            });
            e.register_double(0x00fd_f094, move |_, _| ret(if mode == 2 { 2 } else { 0 }));
            e.register(0x00af_eef0, |_, _| ret(0));
            let path = e.mem.alloc(0x20);
            e.mem.write(path, b"save.dat\0");
            vec![file, path]
        })
        .run()
        .assert_same();
    assert!(open_calls.get() > 0);

    {
        let file_io = |case_diff: Diff, api: u32| {
            case_diff
                .g4a()
                .local_at(api, 3, 4)
                .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
                .setup(move |e, c| {
                    let file = alloc_sentinel(e, 0x20);
                    let mode = c.word(0);
                    e.mem.set_u32(file + 0x10, 0x77);
                    e.mem.set_u8(file + 0xc, u8::from(mode == 0));
                    let ok = mode == 1;
                    e.register_double(api, move |e, a| {
                        e.mem.set_u32(a[3], if ok { a[2] } else { 0 });
                        ret(u32::from(ok))
                    });
                    let err = match mode {
                        2 => 2u32,
                        3 => 3,
                        4 => 0x13,
                        5 => 99,
                        _ => 0,
                    };
                    e.register_double(0x00fd_f094, move |_, _| ret(err));
                    let buf = e.mem.alloc(0x20);
                    let out = alloc_sentinel(e, 8);
                    vec![file, buf, 0x14, 0, out]
                })
        };
        Diff::new(entry!(0x00af_ecd0, g4a::fn_00afecd0(Ptr, u32, u32, u32, Ptr) -> u32))
            .with(|diff| file_io(diff, 0x00fd_f080u32))
            .run()
            .assert_same();
        Diff::new(entry!(0x00af_ede0, g4a::fn_00afede0(Ptr, u32, u32, u32, Ptr) -> u32))
            .with(|diff| file_io(diff, 0x00fd_f0dc))
            .run()
            .assert_same();
    }

    Diff::new(entry!(
        0x00b0_1360,
        g4a::fn_00b01360(u32, u32, u32, u32, u32)
    ))
    .g4a()
    .inputs(&[Input::Of(&[0, 0x1000])])
    .setup(|_, c| vec![c.word(0), 1, 2, 3, 4])
    .run()
    .assert_same();
}

#[test]
fn speedtree_construct_and_destruct() {
    Diff::new(entry!(0x00b0_2ef0, g4a::fn_00b02ef0(Ptr) -> Ptr))
        .g4a_float()
        .local_at(0x00b0_ddc0, 1, 4)
        .inputs(&[Input::Of(&[0, 2]), Input::Of(&[0, 1, 2]), Input::Flag])
        .setup(|e, c| {
            install_critsec(e);
            for page in [
                0x0101_6000,
                0x0101_8000,
                0x0104_e000,
                0x010a_4000,
                0x011f_6000,
                0x011f_8000,
            ] {
                e.map(page, 0x1000);
            }
            // Fractional asymmetric float constants from the executable, varied case, and sNaN quieting
            let (rad, exp, inc) = match c.word(1) {
                0 => (0.07f32, 0.7f32, 0.5f32),
                1 => (0.3125f32, 1.375f32, 0.6875f32),
                _ => (f32::from_bits(0x7f80_1234), 0.73f32, 0.29f32),
            };
            e.mem.set_f32(0x0104_eab4, rad);
            e.mem.set_f32(0x0101_8238, exp);
            e.mem.set_f32(0x0101_6248, inc);
            e.mem.write(0x010a_4934, b"CSpeedTreeRT::CSpeedTreeRT\0");
            e.mem.set_u32(0x011f_8b7c, c.word(0));
            e.mem.set_u32(0x011f_8bf8, 0x7777);
            // Every member allocation except the size array and reference count is guarded.
            let fail_members = c.word(2) != 0;
            e.register_double(0x00aa_3e40, move |e, a| {
                if fail_members && !matches!(a[1], 4 | 0x1c) {
                    return ret(0);
                }
                ret(alloc_sentinel(e, a[1].max(0x10)))
            });
            e.register(0x00aa_4060, |_, _| Ret::default());
            for addr in [
                0x00b3_73c0,
                0x00b2_e810,
                0x00b2_ac80,
                0x00b2_9fd0,
                0x00b2_7660,
                0x00b2_7060,
                0x00b0_dce0,
                0x00b1_7fd0,
            ] {
                e.register(addr, |_, a| ret(a[0]));
            }
            e.register(0x00b0_ddc0, |e, a| {
                e.mem.set_u32(a[0], e.mem.u32(a[1]));
                Ret::default()
            });
            vec![alloc_sentinel(e, 0xa0)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00b0_3b30, g4a::fn_00b03b30(Ptr)))
        .g4a()
        .local_at(0x00b1_0430, 0, 8)
        .local_at(0x00b0_eca0, 0, 8)
        .local_at(0x00b0_eca0, 1, 8)
        .local_at(0x00b0_df00, 1, 8)
        .inputs(&[Input::Flag, Input::Of(&[1, 2]), Input::Of(&[1, 2])])
        .setup(|e, c| {
            install_critsec(e);
            e.map(0x011f_6000, 0x1000);
            e.map(0x011f_8000, 0x1000);
            let is_instance = c.word(0) != 0;
            let shared_ref = c.word(1);
            let tree_count = c.word(2);
            e.mem.set_u32(0x011f_8b7c, tree_count);
            let this = alloc_sentinel(e, 0xa0);
            let arr = e.mem.alloc(0x10);
            e.mem.set_u32(arr, this);
            e.mem.set_u32(0x011f_8bdc + 0xc, arr);
            e.mem.set_u32(0x011f_8bdc + 0x10, arr + 4);
            let sc = e.mem.alloc(4);
            e.mem.set_u32(sc, shared_ref);
            e.mem.set_u32(this + 0x30, sc);
            let inst_list = alloc_sentinel(e, 0x20);
            let storage = e.mem.alloc(0x10);
            e.mem.set_u32(inst_list, storage);
            e.mem.set_u32(inst_list + 0xc, arr);
            e.mem.set_u32(inst_list + 0x10, arr + 4);
            e.mem.set_u32(this + 0x38, inst_list);
            let parent = if is_instance { e.mem.alloc(0x10) } else { 0 };
            e.mem.set_u32(this + 0x34, parent);
            let engine_obj = alloc_sentinel(e, 0x10);
            let vt = make_vtable(e, &[(0, 0x0390_0200)]);
            e.mem.set_u32(engine_obj, vt);
            e.register(0x0390_0200, |_, _| Ret::default());
            e.mem.set_u32(this, engine_obj);
            for off in [
                4u32, 8, 0xc, 0x10, 0x14, 0x2c, 0x40, 0x4c, 0x50, 0x58, 0x5c, 0x60, 0x68,
            ] {
                let p = alloc_sentinel(e, 0x50);
                let data = e.mem.alloc(0x10);
                e.mem.set_u32(p, data);
                e.mem.set_u32(this + off, p);
            }
            e.register(0x00aa_4060, |_, _| Ret::default());
            e.register(0x00b1_0430, |e, a| {
                e.mem.set_u32(a[0], a[2]);
                e.mem.set_u32(a[0] + 4, a[1]);
                ret(a[0])
            });
            e.register(0x00b0_eca0, |e, a| {
                ret(u32::from(e.mem.u32(a[0] + 4) == e.mem.u32(a[1] + 4)))
            });
            for addr in [
                0x00b0_df00,
                0x00b0_53e0,
                0x00b2_e9c0,
                0x00b2_76f0,
                0x00b0_e7f0,
                0x00b0_ea80,
                0x00b0_4420,
                0x00b1_81b0,
                0x0044_a730,
                0x00b3_7a00,
            ] {
                e.register(addr, |_, a| ret(a.first().copied().unwrap_or(0)));
            }
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn occlusion_and_render_passes() {
    Diff::new(entry!(0x00b6_31d0, g4a::fn_00b631d0(Ptr)))
        .g4a()
        .local_at(0x00c4_edf0, 1, 4)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            e.map(0x011f_6000, 0x1000);
            let this = alloc_sentinel(e, 0x160);
            let arr = e.mem.alloc(0x10);
            let q0 = alloc_sentinel(e, 0x10);
            let q1 = alloc_sentinel(e, 0x10);
            let q2 = alloc_sentinel(e, 0x10);
            let q3 = alloc_sentinel(e, 0x10);
            e.mem.set_u32(arr, q0);
            e.mem.set_u32(arr + 4, 0);
            e.mem.set_u32(arr + 8, q1);
            e.mem.set_u32(this + 0x8c, arr);
            e.mem
                .set_u16(this + 0x8a, if c.word(0) != 0 { 3 } else { 0 });
            e.mem.set_u16(this + 0x88, 3);
            e.mem.set_u32(this + 0x48, q2);
            e.mem.set_u32(this + 0x5c, 0);
            e.mem
                .set_u32(this + 0x70, if c.word(0) != 0 { q3 } else { 0 });
            let d1 = alloc_sentinel(e, 0x20);
            let d2 = alloc_sentinel(e, 0x20);
            let q4 = alloc_sentinel(e, 0x10);
            e.mem.set_u32(d1 + 0x14, q4);
            e.mem.set_u32(d2 + 0x14, 0);
            let n2 = alloc_sentinel(e, 0x10);
            let n1 = alloc_sentinel(e, 0x10);
            e.mem.set_u32(n2, 0);
            e.mem.set_u32(n2 + 8, d2);
            e.mem.set_u32(n1, n2);
            e.mem.set_u32(n1 + 8, d1);
            e.mem.set_u32(this + 0x140, n1);
            e.mem.set_u32(this + 0x148, u32::from(c.word(0) != 0));
            e.register_double(0x00c4_edf0, move |e, a| {
                if a[0] == q4 {
                    e.mem.set_u32(this + 0x148, 0);
                }
                ret(1)
            });
            e.register(0x00c4_ed40, |_, _| Ret::default());
            e.register(0x00aa_4060, |_, _| Ret::default());
            vec![this]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00b6_3320, g4a::fn_00b63320(u32, u32) -> u32))
        .g4a_float()
        .inputs(&[
            Input::Of(&[0x10, 0x1c8, 0x58, 0x1cb]),
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 1, 2, 3]),
        ])
        .setup(|e, c| {
            for page in [0x011a_9000, 0x011f_4000, 0x011f_9000, 0x011f_a000] {
                e.map(page, 0x1000);
            }
            e.mem.set_u32(0x011f_4748, 0x5555_1234);
            e.mem.set_u8(0x011f_94a6, (c.word(2) & 1) as u8);
            e.mem.set_u8(0x011f_91a7, ((c.word(2) >> 1) & 1) as u8);
            for i in 0..4u32 {
                e.mem.set_u32(0x011a_9bd0 + 4 * i, 0x1000 + i * 0x111);
            }
            let geom = alloc_sentinel(e, 0x40);
            let vt = make_vtable(e, &[(0xdc, 0x0390_0300)]);
            e.mem.set_u32(geom, vt);
            e.register(0x0390_0300, |_, a| ret(a[1] ^ 0x42));
            let pass = alloc_sentinel(e, 0x20);
            e.mem.set_u32(pass, geom);
            let lights = e.mem.alloc(0x10);
            e.mem.set_u32(lights, 0x7001);
            e.mem.set_u32(lights + 4, 0x7002);
            e.mem.set_u8(pass + 9, if c.word(1) == 2 { 2 } else { 0 });
            e.mem.set_u32(pass + 0xc, lights);
            let prop = alloc_sentinel(e, 0x80);
            e.mem
                .set_u32(prop + 0x1c, if c.word(1) == 1 { 0x20 } else { 3 });
            e.mem.set_f32(prop + 0x6c, 1.375f32);
            let ret_prop = if c.word(1) == 0 { 0 } else { prop };
            e.register_double(0x00a5_9d30, move |_, _| ret(ret_prop));
            e.register(0x00bb_b840, |_, _| Ret::default());
            e.register(0x00b7_04c0, |_, _| Ret::default());
            e.register(0x00b7_1360, |_, _| Ret::default());
            vec![pass, c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn shader_tables_and_passes() {
    Diff::new(entry!(0x00b7_9de0, g4a::fn_00b79de0(Ptr)))
        .g4a()
        .setup(|e, _| {
            install_interlocked(e);
            e.map(0x011f_d000, 0x3000);
            let vt = make_vtable(e, &[(4, 0x0390_0400)]);
            e.register(0x0390_0400, |_, _| Ret::default());
            for slot in [0x011f_dd88u32, 0x011f_da48, 0x011f_ebd8, 0x011f_ec30] {
                let obj = alloc_sentinel(e, 0x10);
                e.mem.set_u32(obj, vt);
                e.mem.set_u32(obj + 4, 1);
                e.mem.set_u32(slot, obj);
            }
            let sh = alloc_sentinel(e, 0x70);
            e.mem.set_u32(sh + 0x64, 1);
            e.mem.set_u32(0x011f_dff8, sh);
            e.register(0x00e8_0190, |_, _| Ret::default());
            e.register(0x00be_0f10, |_, _| Ret::default());
            let this = alloc_sentinel(e, 0xa0);
            for (i, at) in [0x28u32, 0x6c, 0x70, 0x74, 0x78, 0x7c, 0x80, 0x84, 0x88]
                .into_iter()
                .enumerate()
            {
                if i % 2 == 0 {
                    let obj = alloc_sentinel(e, 0x10);
                    e.mem.set_u32(obj, vt);
                    e.mem.set_u32(obj + 4, 1);
                    e.mem.set_u32(this + at, obj);
                } else {
                    e.mem.set_u32(this + at, 0);
                }
            }
            vec![this]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00b7_a170, g4a::fn_00b7a170(Ptr) -> bool))
        .g4a()
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            e.map(0x011f_a000, 0x6000);
            let ok = c.word(0);
            e.register_double(0x00e8_0570, move |_, _| ret(ok));
            e.register(0x00ec_61c0, |e, a| {
                for i in 0..a[2] {
                    e.mem.set_u8(a[0] + i, a[1] as u8);
                }
                ret(a[0])
            });
            let this = alloc_sentinel(e, 0x40);
            let vt = make_vtable(
                e,
                &[
                    (0x12c, 0x0390_0410),
                    (0x130, 0x0390_0410),
                    (0x134, 0x0390_0410),
                ],
            );
            e.mem.set_u32(this, vt);
            e.register(0x0390_0410, |_, _| Ret::default());
            vec![this]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00b7_a380, g4a::fn_00b7a380() -> Ptr))
        .g4a()
        .setup(|e, _| {
            e.map(0x011f_9000, 0x1000);
            let renderer = alloc_sentinel(e, 0x10);
            e.mem.set_u32(0x011f_9508, renderer);
            let shader_vt = make_vtable(
                e,
                &[
                    (0x4c, 0x0390_0424),
                    (0xc0, 0x0390_0424),
                    (0x11c, 0x0390_0424),
                    (0x144, 0x0390_0424),
                    (0x150, 0x0390_0424),
                ],
            );
            e.register(0x0390_0424, |_, _| Ret::default());
            e.register_double(0x00aa_13e0, move |e, a| {
                let s = alloc_sentinel(e, a[0]);
                e.mem.set_u32(s, shader_vt);
                ret(s)
            });
            e.register(0x00b7_9b00, |_, a| ret(a[0]));
            let decl_vt = make_vtable(
                e,
                &[
                    (0x8c, 0x0390_0420),
                    (0x94, 0x0390_0420),
                    (0xb4, 0x0390_0420),
                ],
            );
            e.register(0x0390_0420, |_, _| Ret::default());
            e.register_double(0x00e7_6700, move |e, _| {
                let d = alloc_sentinel(e, 0x10);
                e.mem.set_u32(d, decl_vt);
                ret(d)
            });
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00b7_a6f0, g4a::fn_00b7a6f0(Ptr, u32, u32) -> u32))
        .g4a()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            let this = alloc_sentinel(e, 0x80);
            e.mem.set_u32(this + 0x6c, 0x1001);
            e.mem.set_u32(this + 0x70, 0x1002);
            e.mem.set_u32(this + 0x74, 0x1003);
            e.mem.set_u32(this + 0x78, 0x1004);
            let first = alloc_sentinel(e, 0xd0);
            let second = alloc_sentinel(e, 0x40);
            e.mem.set_u32(first + 0xbc, u32::from(c.word(0) == 0));
            e.mem.set_u32(
                second + 0x20,
                match c.word(0) {
                    1 => 0x1000,
                    2 => 0x4000,
                    _ => 0,
                },
            );
            vec![this, first, second]
        })
        .run()
        .assert_same();

    let pass_calls = Rc::new(Cell::new(0u32));
    let pass_calls_setup = Rc::clone(&pass_calls);
    Diff::new(entry!(0x00b7_a730, g4a::fn_00b7a730(Ptr) -> bool))
        .g4a()
        .inputs(&[Input::Of(&[1, 2])])
        .setup(move |e, c| {
            install_interlocked(e);
            e.map(0x011f_9000, 0x1000);
            e.map(0x011f_d000, 0x3000);
            e.mem.set_u32(0x011f_91c0, c.word(0));
            let pass_obj = alloc_sentinel(e, 0x70);
            e.mem.set_u32(pass_obj + 4, 1);
            e.mem.set_u32(0x011f_dd88, pass_obj);
            let slot_obj = alloc_sentinel(e, 0x70);
            e.mem.set_u32(slot_obj + 0x5c, 0);
            let calls = Rc::clone(&pass_calls_setup);
            e.register_double(0x00e8_04d0, move |e, a| {
                calls.set(calls.get() + 1);
                e.mem.set_u32(a[0], slot_obj);
                Ret::default()
            });
            for addr in [
                0x00be_b070u32,
                0x00be_b830,
                0x00be_22b0,
                0x00be_39e0,
                0x00be_7420,
                0x00be_78e0,
                0x00be_7f40,
                0x00be_8960,
                0x00be_8fb0,
                0x00be_9920,
                0x00be_ac70,
                0x00be_a040,
                0x00bf_66c0,
                0x00be_bd20,
                0x00bf_0720,
                0x00bf_8f70,
                0x00bf_96b0,
                0x00bf_bf60,
                0x00bf_c860,
                0x00c0_1020,
                0x00c0_17c0,
                0x00c0_1c20,
                0x00c0_1f60,
                0x00c0_0be0,
                0x00c0_2340,
            ] {
                e.register(addr, |_, _| ret(1));
            }
            vec![alloc_sentinel(e, 0x40)]
        })
        .run()
        .assert_same();
    assert!(pass_calls.get() >= 0x2f7);

    let pass_cases: &[u32] = &[
        0x24e, 0x1e2, 0x1ec, 0x154, 0x2d6, 0x2d7, 0x14, 0x15, 1, 6, 9, 0x50, 0x235, 0x300,
    ];
    for extra in [false, true] {
        let stages_seen = Rc::new(Cell::new(0u32));
        let stage_setup = Rc::clone(&stages_seen);
        Diff::new(entry!(0x00b7_a870, g4a::fn_00b7a870(u32) -> engine_core::Ret))
            .g4a()
            .inputs(&[Input::Of(pass_cases), Input::Of(&[0, 1, 2]), Input::Flag])
            .setup(move |e, c| {
                e.map(0x011a_d000, 0x1000);
                e.map(0x011f_9000, 0x2000);
                e.map(0x011f_d000, 0x3000);
                e.mem.set_u32(0x011f_91c0, c.word(1));
                e.mem.set_u8(0x011f_941c, c.word(2) as u8);
                e.mem
                    .set_u32(0x011f_91b8, if c.word(2) != 0 { 6 } else { 2 });
                let skip_obj = 0x5555_0007u32;
                e.mem.set_u32(0x011f_9534, skip_obj);
                for i in 0..4u32 {
                    e.mem.set_u32(0x011a_d850 + 4 * i, 0x3333_0000 + i);
                }
                let sh = alloc_sentinel(e, 0xa0);
                e.register_double(0x00b5_5560, move |_, a| {
                    ret(if a[0] == 0xd { 0 } else { sh })
                });
                e.register(0x00c6_63d0, |_, _| Ret::default());
                e.register(0x00c0_2ce0, |_, _| Ret::default());
                e.register(0x00c0_2f70, |_, _| Ret::default());
                e.register(0x00b7_1a10, |_, _| Ret::default());
                let visits = Rc::clone(&stage_setup);
                e.register_double(0x00e7_de90, move |_, _| {
                    visits.set(visits.get() + 1);
                    Ret::default()
                });
                e.register(0x00e7_f5d0, |e, _| ret(alloc_sentinel(e, 0x20)));
                e.register(0x00e7_f430, |_, _| Ret::default());
                let pass_idx = c.word(0);
                if pass_idx < 0x2f7 {
                    let entry_obj = alloc_sentinel(e, 0x40);
                    let stages = e.mem.alloc(0x28);
                    e.mem.set_u32(entry_obj + 0x18, 9);
                    e.mem.set_u32(entry_obj + 0x24, stages);
                    let group = if c.word(1) == 0 {
                        0
                    } else {
                        alloc_sentinel(e, 0x20)
                    };
                    e.mem.set_u32(entry_obj + 0x30, group);
                    for st in 0..9u32 {
                        let s = if st == 1 {
                            0
                        } else {
                            let se = alloc_sentinel(e, 0x10);
                            e.mem.set_u32(
                                se + 8,
                                match st {
                                    2 => 0,
                                    3 => skip_obj,
                                    _ => 0x7777 + st,
                                },
                            );
                            se
                        };
                        e.mem.set_u32(stages + 4 * st, s);
                    }
                    e.mem.set_u32(0x011f_dff8 + 4 * pass_idx, entry_obj);
                }
                if extra {
                    vec![pass_idx, 0]
                } else {
                    vec![pass_idx]
                }
            })
            .run()
            .assert_same();

        assert!(stages_seen.get() >= 5);
    }

    Diff::new(entry!(0x00bc_5a80, g4a::fn_00bc5a80(Ptr)))
        .g4a()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            install_interlocked(e);
            let map_vt = make_vtable(
                e,
                &[(4, 0x0390_0430), (8, 0x0390_0434), (0x68, 0x0390_0438)],
            );
            e.register(0x0390_0430, |_, _| Ret::default());
            e.register(0x0390_0434, |_, _| Ret::default());
            e.register(0x0390_0438, |_, _| Ret::default());
            let this = alloc_sentinel(e, 0xb0);
            e.mem.set_u32(this + 0x18, 0x9000);
            let existing = alloc_sentinel(e, 0x10);
            e.mem.set_u32(existing, map_vt);
            e.mem.set_u32(existing + 4, 2);
            e.mem
                .set_u32(this + 0x30, if c.word(0) == 1 { existing } else { 0 });
            e.mem
                .set_u32(this + 0x34, if c.word(0) == 2 { existing } else { 0 });
            e.register_double(0x00aa_13e0, move |e, a| {
                let m = alloc_sentinel(e, a[0]);
                e.mem.set_u32(m, map_vt);
                e.mem.set_u32(m + 4, 0);
                ret(m)
            });
            e.register(0x00b7_e330, |_, a| ret(a[0]));
            vec![this]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00be_0870, g4a::fn_00be0870(Ptr) -> bool))
        .g4a()
        .inputs(&[Input::Of(&[0, 1, 0x100])])
        .setup(|e, c| {
            let ans = c.word(0);
            e.register_double(0x00e8_0570, move |_, _| ret(ans));
            let this = alloc_sentinel(e, 0x20);
            let vt = make_vtable(
                e,
                &[
                    (0x12c, 0x0390_0440),
                    (0x130, 0x0390_0444),
                    (0x134, 0x0390_0448),
                ],
            );
            e.mem.set_u32(this, vt);
            for a in [0x0390_0440u32, 0x0390_0444, 0x0390_0448] {
                e.register(a, |_, _| Ret::default());
            }
            vec![this]
        })
        .run()
        .assert_same();
}
