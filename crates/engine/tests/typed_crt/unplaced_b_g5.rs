//! Differential tests for the 23 CRT functions in `engine_typed::crt::unplaced_b_g5`.

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::crt::unplaced_b_g5 as u;
use engine_typed::{crt, dispatch};
use std::cell::Cell;
use std::rc::Rc;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn put_cstr(e: &mut Engine, bytes: &[u8]) -> u32 {
    let p = e.mem.alloc(bytes.len() as u32 + 1);
    e.mem.write(p, bytes);
    e.mem.set_u8(p + bytes.len() as u32, 0);
    p
}

fn put_wstr(e: &mut Engine, units: &[u16]) -> u32 {
    let p = e.mem.alloc((units.len() as u32 + 1) * 2);
    for (i, &w) in units.iter().enumerate() {
        e.mem.set_u16(p + 2 * i as u32, w);
    }
    e.mem.set_u16(p + 2 * units.len() as u32, 0);
    p
}

/// Installs real backing memory and Win32 leaf stubs for native `_errno`, `_invalid_parameter`,
/// and `_LocaleUpdate` so tests control `locinfo`, `mbcinfo`, and `updated` without standing in
/// for native CRT functions.
fn install_crt_base(e: &mut Engine, locinfo: u32, mbcinfo: u32, updated: u8) -> (u32, u32) {
    const FLS_GETTER: u32 = 0x0e7e_1000;
    const INV_HANDLER: u32 = 0x0e7e_1010;
    for page in [0x011c_1000u32, 0x011c_2000, 0x0126_f000] {
        if !e.mem.is_mapped(page) {
            e.map(page, 0x1000);
        }
    }
    let ptd = e.mem.alloc(0x214);
    let errno_slot = ptd + 8;
    e.mem.set_u32(errno_slot, 0x6b6b_6b6b);
    e.mem.set_u32(ptd + 0x68, mbcinfo);
    e.mem.set_u32(ptd + 0x6c, locinfo);
    e.mem.set_u32(ptd + 0x70, if updated != 0 { 0 } else { 2 });
    e.mem.set_u32(0x011c_1cbc, 1); // __flsindex
    e.mem.set_u32(0x011c_1cc0, 2); // __tlsindex
    e.mem.set_u32(0x011c_2218, mbcinfo); // __ptmbcinfo
    e.mem.set_u32(0x011c_23f8, locinfo); // __ptlocinfo
    e.mem.set_u32(0x011c_2310, 1); // __globallocalestatus
    e.mem.set_u32(0x0126_fd9c, INV_HANDLER);
    e.register(0x00fd_f094, |_, _| ret(0)); // GetLastError
    e.register(0x00fd_f1dc, |_, _| ret(0)); // SetLastError
    e.register(0x00fd_f044, |_, _| ret(FLS_GETTER)); // TlsGetValue
    e.register_double(FLS_GETTER, move |_, _| ret(ptd));
    e.register(0x00fd_f198, |_, _| ret(0x7c80_0000)); // GetModuleHandleW
    e.register(0x00fd_f0ac, |_, _| ret(0)); // GetProcAddress -> raw decode
    e.register(INV_HANDLER, |_, _| ret(0));
    (errno_slot, ptd)
}

#[test]
fn unplaced_b_g5_strrchr_strstr_and_shifts() {
    // 00ec6e30: strrchr (first, middle, repeated, NUL terminator, missing, high bits in char)
    Diff::new(entry!(0x00ec_6e30, u::strrchr(Ptr, u32) -> Ptr))
        .family(&crt::CRT)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, case| {
            let s = put_cstr(e, b"abracadabra");
            let ch = match case.word(0) {
                0 => u32::from(b'a'),
                1 => u32::from(b'r') | 0x1234_0000,
                2 => u32::from(b'b'),
                3 => 0,
                4 => u32::from(b'z'),
                _ => u32::from(b'a') | 0xffff_ff00,
            };
            vec![s, ch]
        })
        .run()
        .assert_same();

    // 00ec7750: strstr (empty, 1-char via strchr, 2-char, 3-char, 4-char, partial-match restart, missing)
    Diff::new(entry!(0x00ec_7750, u::strstr(Ptr, Ptr) -> Ptr))
        .family(&crt::CRT)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
        .setup(|e, case| {
            let hay = put_cstr(e, b"aabaaababaabaac");
            let pat: &[u8] = match case.word(0) {
                0 => b"",
                1 => b"c",
                2 => b"z",
                3 => b"ba",
                4 => b"aabaa",
                5 => b"abaac",
                6 => b"aabaad",
                _ => b"aaab",
            };
            vec![hay, put_cstr(e, pat)]
        })
        .run()
        .assert_same();

    // 00ec77e0: allshr (positive, negative, count 0, 1, 31, 32, 63, 64, 129)
    Diff::new(entry!(0x00ec_77e0, u::allshr(u64, u32) -> u64))
        .family(&crt::CRT)
        .inputs(&[
            Input::Of(&[0x1234_5678, 0x89ab_cdef, 0, 0xffff_ffff]),
            Input::Of(&[0x7fed_cba9, 0x8000_0001, 0, 0xffff_ffff]),
            Input::Of(&[0, 1, 17, 31, 32, 33, 63, 64, 129]),
        ])
        .run()
        .assert_same();

    // 00ec7810: allshl
    Diff::new(entry!(0x00ec_7810, u::allshl(u64, u32) -> u64))
        .family(&crt::CRT)
        .inputs(&[
            Input::Of(&[0x1234_5678, 0x89ab_cdef, 0, 0xffff_ffff]),
            Input::Of(&[0x7fed_cba9, 0x8000_0001, 0, 0xffff_ffff]),
            Input::Of(&[0, 1, 17, 31, 32, 33, 63, 64, 129]),
        ])
        .run()
        .assert_same();
}

#[test]
fn unplaced_b_g5_watson_memmove_clock_inittime() {
    // 00ec7b08: invoke_watson (debugger=0/1 x filter=0/1; always panics via TerminateProcess)
    Diff::new(entry!(
        0x00ec_7b08,
        u::invoke_watson(u32, u32, u32, u32, u32)
    ))
    .family(&crt::CRT)
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1])])
    .expect_stops(|_| true)
    .setup(|e, case| {
        if !e.mem.is_mapped(0x0127_0000) {
            e.map(0x0127_0000, 0x1000);
        }
        e.mem.set_u32(0x0127_0a60, 0xdead_beef);
        let dbg = case.word(0);
        let flt = case.word(1);
        e.register_double(0x00fd_f0f0, move |_, _| ret(dbg));
        e.register(0x00fd_f180, |_, _| ret(0));
        e.register_double(0x00fd_f17c, move |_, _| ret(flt));
        e.register(0x00fd_f110, |_, _| ret(0x1234_5678));
        e.register(0x00fd_f178, |_, _| ret(1));
        vec![0, 0, 0, 0, 0]
    })
    .run()
    .assert_same();

    // 00ec7ce3: checked_move (size 0, null dst, null src, ERANGE, valid overlapping move)
    Diff::new(entry!(
        0x00ec_7ce3,
        u::checked_move(Ptr, u32, Ptr, u32) -> u32
    ))
    .family_with_doubles(&crt::CRT)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        install_crt_base(e, 0, 0, 0);
        let buf = e.mem.alloc(0x20);
        for i in 0..0x20u32 {
            e.mem.set_u8(buf + i, (0x41 + i) as u8);
        }
        match case.word(0) {
            0 => vec![0, 0, 0, 0],
            1 => vec![0, 8, buf, 4],
            2 => vec![buf, 8, 0, 4],
            3 => vec![buf, 4, buf + 8, 6],
            _ => vec![buf + 3, 12, buf, 10], // overlapping memmove
        }
    })
    .run()
    .assert_same();

    // 00ec7d95: inittime
    Diff::new(entry!(0x00ec_7d95, u::inittime() -> u32))
        .family(&crt::CRT)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            if !e.mem.is_mapped(0x0126_f000) {
                e.map(0x0126_f000, 0x1000);
            }
            e.mem.set_u32(0x0126_fda0, 0x6b6b_6b6b);
            e.mem.set_u32(0x0126_fda4, 0x6b6b_6b6b);
            let (lo, hi) = if case.word(0) == 0 {
                (0x89ab_cdefu32, 0x01db_1234u32)
            } else {
                (0xffff_fff0u32, 0x0000_0002u32)
            };
            e.register_double(0x00fd_f184, move |e, a| {
                e.mem.set_u32(a[0], lo);
                e.mem.set_u32(a[0] + 4, hi);
                ret(0)
            });
            vec![]
        })
        .run()
        .assert_same();

    // 00ec7d50: clock (normal delta + low-word borrow/carry path)
    Diff::new(entry!(0x00ec_7d50, u::clock() -> u32))
        .family(&crt::CRT)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            if !e.mem.is_mapped(0x0126_f000) {
                e.map(0x0126_f000, 0x1000);
            }
            let (s_lo, s_hi, n_lo, n_hi) = if case.word(0) == 0 {
                (
                    0x1000_0000u32,
                    0x01db_0000u32,
                    0x1005_0000u32,
                    0x01db_0000u32,
                )
            } else {
                // triggers borrow when subtracting start_low and carry when adding time_low
                (
                    0xf000_0000u32,
                    0x01db_0000u32,
                    0x0020_0000u32,
                    0x01db_0001u32,
                )
            };
            e.mem.set_u32(0x0126_fda0, s_lo);
            e.mem.set_u32(0x0126_fda4, s_hi);
            e.register_double(0x00fd_f184, move |e, a| {
                e.mem.set_u32(a[0], n_lo);
                e.mem.set_u32(a[0] + 4, n_hi);
                ret(0)
            });
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn unplaced_b_g5_strnicmp_wcsicmp_and_makepath() {
    // 00ec7dce: strnicmp_l (count=0, null, count>INT_MAX, C-locale ascii_strnicmp, custom LC_CTYPE loop)
    let tolower_calls = Rc::new(Cell::new(0usize));
    let tc = tolower_calls.clone();
    Diff::new(entry!(
        0x00ec_7dce,
        u::strnicmp_l(Ptr, Ptr, u32, u32) -> i32
    ))
    .family_with_doubles(&crt::CRT)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .setup(move |e, case| {
        let locinfo = e.mem.alloc(0x20);
        let ctype = if case.word(0) >= 4 { 0x409 } else { 0 };
        e.mem.set_u32(locinfo + 0x14, ctype);
        install_crt_base(e, locinfo, 0, u8::from(case.word(0) % 2 == 1));
        let tc1 = tc.clone();
        e.register_double(0x00ec_6695, move |_, a| {
            tc1.set(tc1.get() + 1);
            let b = (a[0] & 0xff) as u8;
            ret(u32::from(b.to_ascii_lowercase()))
        });
        let a = put_cstr(e, b"HelloWorld");
        let b_eq = put_cstr(e, b"helloWORLD");
        let b_diff = put_cstr(e, b"helloXorld");
        match case.word(0) {
            0 => vec![a, b_eq, 0, 0],
            1 => vec![0, b_eq, 5, 0],
            2 => vec![a, b_eq, 0x8000_0000, 0],
            3 => vec![a, b_diff, 8, 0],
            4 => vec![a, b_eq, 10, 0],
            5 => vec![a, b_diff, 10, 0],
            _ => vec![a, b_eq, 5, 0],
        }
    })
    .run()
    .assert_same();
    assert!(tolower_calls.get() > 0);

    // 00ec825b: makepath_s (null/zero, full path w/o trailing slash, trailing slash, dot ext, overflow at each stage)
    Diff::new(entry!(
        0x00ec_825b,
        u::makepath_s(Ptr, u32, Ptr, Ptr, Ptr, Ptr) -> u32
    ))
    .family_with_doubles(&crt::CRT)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13])])
    .setup(|e, case| {
        install_crt_base(e, 0, 0, 0);
        e.register(0x00ed_5d3e, |_, a| ret(a[1].wrapping_sub(1)));
        let out = e.mem.alloc(0x40);
        e.mem.write(out, &[0x6b; 0x40]);
        let drive = put_cstr(e, b"C");
        let dir_no_slash = put_cstr(e, b"Data\\Video");
        let dir_slash = put_cstr(e, b"Data/Video/");
        let fname = put_cstr(e, b"intro");
        let ext_no_dot = put_cstr(e, b"bik");
        let ext_dot = put_cstr(e, b".bik");
        match case.word(0) {
            0 => vec![0, 0x20, drive, dir_no_slash, fname, ext_no_dot],
            1 => vec![out, 0, drive, dir_no_slash, fname, ext_no_dot],
            2 => vec![out, 0x40, drive, dir_no_slash, fname, ext_no_dot],
            3 => vec![out, 0x40, drive, dir_slash, fname, ext_dot],
            4 => vec![out, 2, drive, dir_no_slash, fname, ext_no_dot], // drive overflow
            5 => vec![out, 10, drive, dir_no_slash, fname, ext_no_dot], // dir overflow
            6 => vec![out, 15, drive, dir_no_slash, fname, ext_no_dot], // fname overflow
            8 => vec![out, 1, 0, 0, 0, 0],
            9 => vec![out, 23, drive, dir_no_slash, fname, ext_no_dot],
            10 => vec![out, 22, drive, dir_no_slash, fname, ext_no_dot],
            11 => vec![out, 13, drive, dir_no_slash, fname, ext_no_dot],
            12 => vec![out, 1, 0, 0, 0, ext_no_dot],
            13 => vec![
                out,
                0x40,
                drive + 1,
                dir_no_slash + 10,
                fname + 5,
                ext_dot + 4,
            ],
            _ => vec![out, 19, drive, dir_no_slash, fname, ext_no_dot], // ext overflow
        }
    })
    .run()
    .assert_same();

    // 00ecbf60: wcsicmp_l & 00ecc071: wcsicmp
    let tow_calls = Rc::new(Cell::new(0usize));
    let tw = tow_calls.clone();
    Diff::new(entry!(0x00ec_bf60, u::wcsicmp_l(Ptr, Ptr, u32) -> i32))
        .family_with_doubles(&crt::CRT)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(move |e, case| {
            let locinfo = e.mem.alloc(0x20);
            e.mem
                .set_u32(locinfo + 0x14, if case.word(0) >= 3 { 0x409 } else { 0 });
            install_crt_base(e, locinfo, 0, 1);
            let tw1 = tw.clone();
            e.register_double(0x00ed_d3f0, move |_, a| {
                tw1.set(tw1.get() + 1);
                let c = (a[0] & 0xffff) as u16;
                ret(u32::from(if (0x41..=0x5a).contains(&c) {
                    c + 0x20
                } else {
                    c
                }))
            });
            let s1 = put_wstr(e, &[0x41, 0x62, 0x43]);
            let s2 = put_wstr(e, &[0x61, 0x42, 0x63]);
            let s3 = put_wstr(e, &[0x61, 0x42, 0x64]);
            match case.word(0) {
                0 => vec![0, s2, 0],
                1 => vec![s1, s2, 0],
                2 => vec![s1, s3, 0],
                3 => vec![s1, s2, 0],
                _ => vec![s1, s3, 0],
            }
        })
        .run()
        .assert_same();
    assert!(tow_calls.get() > 0);

    Diff::new(entry!(0x00ec_c071, u::wcsicmp(Ptr, Ptr) -> i32))
        .family_with_doubles(&crt::CRT)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            if !e.mem.is_mapped(0x0126_f000) {
                e.map(0x0126_f000, 0x1000);
            }
            let locinfo = e.mem.alloc(0x20);
            e.mem.set_u32(locinfo + 0x14, 0);
            install_crt_base(e, locinfo, 0, 0);
            e.mem.set_u32(0x0126_fdf4, u32::from(case.word(0) == 3));
            let s1 = put_wstr(e, &[0x46, 0x6f, 0x4f]);
            let s2 = put_wstr(e, &[0x66, 0x4f, 0x6f]);
            let s3 = put_wstr(e, &[0x66, 0x4f, 0x70]);
            match case.word(0) {
                0 => vec![0, s2],
                1 => vec![s1, s2],
                2 => vec![s1, s3],
                _ => vec![s1, s3],
            }
        })
        .goes_by_address(&[0x00ec_bf60])
        .run()
        .assert_same();
}

#[test]
fn unplaced_b_g5_multibyte_compare_and_search() {
    // Helper to build a multibyte mbcinfo table where 0x81 is a lead byte and 'a'..'z' have lower flag
    let make_mbcinfo = |e: &mut Engine, is_mb: u32| -> u32 {
        let mb = e.mem.alloc(0x240);
        e.mem.set_u32(mb + 4, 932);
        e.mem.set_u32(mb + 8, is_mb);
        e.mem.set_u32(mb + 0xc, 0x411);
        e.mem.set_u8(mb + 0x1d + 0x81, 0x04); // lead byte
        for ch in b'a'..=b'z' {
            e.mem.set_u8(mb + 0x1d + u32::from(ch), 0x10);
            e.mem.set_u8(mb + 0x11d + u32::from(ch), ch - 0x20);
        }
        mb
    };

    // 00ec811d: mbscmp_l (null, single-byte strcmp, multibyte equal/less/greater/dangling lead byte)
    Diff::new(entry!(0x00ec_811d, u::mbscmp_l(Ptr, Ptr, u32) -> i32))
        .family_with_doubles(&crt::CRT)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(move |e, case| {
            let mb = make_mbcinfo(e, u32::from(case.word(0) >= 2));
            install_crt_base(e, 0, mb, 1);
            let a = put_cstr(e, &[0x81, 0x40, b'a', 0]);
            let b_eq = put_cstr(e, &[0x81, 0x40, b'a', 0]);
            let b_gt = put_cstr(e, &[0x81, 0x41, b'a', 0]);
            let b_lt = put_cstr(e, &[0x81, 0x3f, b'a', 0]);
            let dangling = put_cstr(e, &[0x81]);
            match case.word(0) {
                0 => vec![0, b_eq, 0],
                1 => vec![put_cstr(e, b"abc"), put_cstr(e, b"abd"), 0],
                2 => vec![a, b_eq, 0],
                3 => vec![a, b_gt, 0],
                4 => vec![a, b_lt, 0],
                _ => vec![dangling, b_eq, 0],
            }
        })
        .run()
        .assert_same();

    // 00ec8364: mbsicmp_l (null, single-byte stricmp_l, multibyte lower/lead 1-byte/2-byte/fail/dangling)
    Diff::new(entry!(0x00ec_8364, u::mbsicmp_l(Ptr, Ptr, u32) -> i32))
        .family_with_doubles(&crt::CRT)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10])])
        .setup(move |e, case| {
            let mb = make_mbcinfo(e, u32::from(case.word(0) >= 2));
            install_crt_base(e, 0, mb, 1);
            e.register(0x00ec_680f, |_, _| ret((-1i32) as u32));
            let map_mode = case.word(0);
            let replacement = make_mbcinfo(e, 1);
            e.mem.set_u8(replacement + 0x1d + 0x81, 0);
            let count = e.mem.alloc(4);
            e.mem.set_u32(count, 0);
            e.register_double(0x00ed_0883, move |e, a| {
                let calls = e.mem.u32(count) + 1;
                e.mem.set_u32(count, calls);
                if map_mode == 7 {
                    assert_eq!(calls, 1);
                    e.mem.set_u32(a[0] + 4, replacement);
                }
                if map_mode == 8 && calls == 2 {
                    return ret(0);
                }
                let src = a[3];
                let dst = a[5];
                let b0 = e.mem.u8(src);
                let b1 = e.mem.u8(src + 1);
                if map_mode == 5 {
                    return ret(0); // fail
                }
                if map_mode == 6 {
                    e.mem.set_u8(dst, b1.to_ascii_uppercase());
                    return ret(1);
                }
                e.mem.set_u8(dst, b0);
                e.mem.set_u8(dst + 1, b1.to_ascii_uppercase());
                ret(2)
            });
            let s1 = put_cstr(e, &[0x81, b'a', b'b']);
            let s2 = put_cstr(e, &[0x81, b'A', b'B']);
            let s3 = put_cstr(e, &[0x81, b'A', b'c']);
            let dang = put_cstr(e, &[0x81]);
            match case.word(0) {
                0 => vec![0, s2, 0],
                1 => vec![s1, s2, 0],
                2 => vec![s1, s2, 0],
                3 => vec![s1, s3, 0],
                4 => vec![dang, s2, 0],
                5 => vec![s1, s2, 0],
                9 => vec![s1, 0, 0],
                10 => vec![s1, dang, 0],
                _ => vec![s1, s2, 0],
            }
        })
        .run()
        .assert_same();

    // 00ee6c70: mbschr_l (null, single-byte strchr, multibyte ASCII match, 2-byte match, NUL match, dangling, missing)
    Diff::new(entry!(0x00ee_6c70, u::mbschr_l(Ptr, u32, u32) -> Ptr))
        .family_with_doubles(&crt::CRT)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
        .setup(move |e, case| {
            let mb = make_mbcinfo(e, u32::from(case.word(0) >= 2));
            install_crt_base(e, 0, mb, 1);
            let s = put_cstr(e, &[b'x', 0x81, 0x42, b'y']);
            let dang = put_cstr(e, &[b'x', 0x81]);
            match case.word(0) {
                0 => vec![0, u32::from(b'x'), 0],
                1 => vec![s, u32::from(b'y'), 0],
                2 => vec![s, u32::from(b'y'), 0],
                3 => vec![s, 0x8142, 0],
                4 => vec![s, 0, 0],
                5 => vec![dang, u32::from(b'y'), 0],
                _ => vec![s, u32::from(b'z'), 0],
            }
        })
        .run()
        .assert_same();
}

// Let ansicp parse the decimal locale code through atol and strtol.
fn ansi_page(e: &mut Engine, info: u32, text: &'static [u8]) {
    let ctype = e.mem.alloc(512);
    for digit in b'0'..=b'9' {
        e.mem.set_u16(ctype + 2 * u32::from(digit), 0x84);
    }
    e.mem.set_u32(info + 0xc8, ctype);
    e.mem.set_u32(0x0126_fdf4, 1);
    e.register_double(0x00fd_f268, move |e, a| {
        if text.is_empty() {
            return ret(0);
        }
        e.mem.set_cstr(a[2], text);
        ret(text.len() as u32 + 1)
    });
}

#[test]
fn unplaced_b_g5_collate_and_compare_string() {
    // 00ee6478: crt_compare_string_a_stat (probe -> mode 1 wide stack/heap/zero-count/CPInfo + mode 2 ANSI convertcp + invalid count)
    Diff::new(entry!(
        0x00ee_6478,
        u::crt_compare_string_a_stat(Ptr, Ptr, u32, u32, i32, Ptr, i32, u32) -> i32
    ))
    // The translated convertcp zeroes the wide buffer through mem::memset.
    .translation_calls_plainly(&[0x00ec_61c0])
    .family(&crt::CRT)
    .family(&engine_core::typed::leaf::LEAVES)
    .family(&dispatch::DISPATCH)
    .inputs(&[Input::Of(&[
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24,
        25, 26,
    ])])
    .setup(|e, case| {
        if !e.mem.is_mapped(0x0127_0000) {
            e.map(0x0127_0000, 0x1000);
        }
        if !e.mem.is_mapped(0x0101_1000) {
            e.map(0x0101_1000, 0x1000);
        }
        e.mem.set_u32(0x0127_08e0, 0);
        let locinfo = e.mem.alloc(0xe0);
        e.mem.set_u32(locinfo + 4, 1252);
        e.mem.set_u32(locinfo + 0x14, 0x409);
        let upd = e.mem.alloc(0x10);
        e.mem.set_u32(upd, locinfo);
        e.mem.set_u32(upd + 8, 0);
        e.mem.set_u32(upd + 12, 0);

        let mode = case.word(0);
        // Stub Win32 APIs + overridable malloc/free
        e.register_double(0x00fd_f1f8, move |_, a| {
            // CompareStringW: probe fails on mode 5 & 6 -> switches to ANSI mode 2
            if a[0] == 0 && matches!(mode, 5 | 6 | 20..=22) {
                return ret(0);
            }
            ret(3)
        });
        e.register(0x00fd_f094, |_, _| ret(0x78)); // ERROR_CALL_NOT_IMPLEMENTED
        e.register_double(0x00fd_f1d8, move |e, a| {
            if mode == 19 {
                return ret(0);
            }
            // GetCPInfo: MaxCharSize=2, LeadByte=[0x81, 0x9f, 0, 0]
            e.mem.set_u32(a[1], 2);
            e.mem.set_u8(a[1] + 6, 0x81);
            e.mem.set_u8(a[1] + 7, 0x9f);
            e.mem.set_u8(a[1] + 8, 0);
            ret(1)
        });
        e.register_double(0x00fd_f128, move |e, a| {
            // MultiByteToWideChar: return 600 wide chars on mode 7 to exercise malloc (> 0x400)
            let phase = e.mem.u32(upd + 8);
            e.mem.set_u32(upd + 8, phase + 1);
            if mode == phase + 12 {
                return ret(0);
            }
            if mode == 16 {
                return ret(0x8000_0000);
            }
            let want = if matches!(mode, 7 | 17 | 18) { 600 } else { 4 };
            if a[5] != 0 {
                e.mem.set_u16(a[4], 0x41);
            }
            ret(want)
        });
        e.register(0x00fd_f208, |_, _| ret(1)); // CompareStringA
        install_crt_base(e, locinfo, 0, 0);
        e.register(0x00fd_f094, |_, _| ret(0x78));
        ansi_page(
            e,
            locinfo,
            match mode {
                6 | 20 | 21 => b"932",
                22 => b"",
                _ => b"1252",
            },
        );
        if !e.mem.is_mapped(0x00fd_f000) {
            e.map(0x00fd_f000, 0x1000);
        }
        for import in [0x00fd_f128, 0x00fd_f170, 0x00fd_f1d8] {
            e.mem.set_u32(import, import);
        }
        e.register(0x00fd_f170, |e, a| {
            if a[5] != 0 {
                e.mem.write(a[4], b"abc");
            }
            ret(3)
        });
        e.register_double(0x00ed_0d24, move |e, a| {
            let count = e.mem.u32(upd + 12);
            e.mem.set_u32(upd + 12, count + 1);
            if mode == count + 20 {
                return ret(0);
            }
            ret(e.mem.alloc(a[0] * a[1]))
        });
        e.register_double(0x00ec_d1c7, move |e, a| {
            let count = e.mem.u32(upd + 12);
            e.mem.set_u32(upd + 12, count + 1);
            if mode == count + 17 {
                return ret(0);
            }
            ret(e.mem.alloc(a[0]))
        });
        e.register(0x00ec_d291, |_, _| ret(0));

        let s1 = put_cstr(e, b"abc");
        let s2 = put_cstr(e, b"def");
        let lead = put_cstr(e, &[0x81]);
        match mode {
            0 => vec![upd, s1, 0x409, 1, 3, s2, 3, 0], // wide stack buffer
            1 => vec![upd, s1, 0x409, 1, (-2i32) as u32, s2, 3, 1252], // count1 < -1
            2 => vec![upd, s1, 0x409, 1, 0, s2, 0, 1252], // both 0 -> 2
            3 => vec![upd, lead, 0x409, 1, 1, s2, 0, 1252], // lead byte -> 2
            4 => vec![upd, s1, 0x409, 1, 0, s2, 1, 1252], // non-lead -> 1
            5 => vec![upd, s1, 0, 1, 3, s2, 3, 0],     // ANSI same CP
            6 => vec![upd, s1, 0x409, 1, 3, s2, 3, 1252], // ANSI convertcp
            7 => vec![upd, s1, 0x409, 1, 3, s2, 3, 1252], // wide heap malloc > 0x400
            9 => vec![upd, s1, 0x409, 1, 1, s2, (-2i32) as u32, 1252],
            10 => vec![upd, s1, 0x409, 1, 3, s2, 0, 1252],
            11 | 19 => vec![upd, s1, 0x409, 1, 0, lead, 1, 1252],
            23 => vec![upd, s1, 0x409, 1, 1, s2, 0, 1252],
            24 => vec![upd, s1, 0x409, 1, 0, s2, u32::MAX, 1252],
            25 => vec![upd, s1, 0x409, 1, u32::MAX, s2, u32::MAX, 1252],
            26 => {
                e.mem.set_u32(0x0127_08e0, 3);
                vec![upd, s1, 0x409, 1, 3, s2, 3, 1252]
            }
            12..=22 => vec![upd, s1, 0x409, 1, 3, s2, 3, 1252],
            _ => vec![upd, s1, 0x409, 1, 0, s2, 3, 1252], // count2 > 1 -> 1
        }
    })
    .run()
    .assert_same();

    // 00ee67e8: crt_compare_string_a
    Diff::new(entry!(
        0x00ee_67e8,
        u::crt_compare_string_a(u32, u32, u32, Ptr, i32, Ptr, i32, u32) -> i32
    ))
    .family(&crt::CRT)
    .family(&engine_core::typed::leaf::LEAVES)
    .family(&dispatch::DISPATCH)
    .setup(|e, _| {
        let locinfo = e.mem.alloc(0xe0);
        install_crt_base(e, locinfo, 0, 1);
        if !e.mem.is_mapped(0x0127_0000) {
            e.map(0x0127_0000, 0x1000);
        }
        e.mem.set_u32(0x0127_08e0, 2);
        ansi_page(e, locinfo, b"1252");
        e.register(0x00fd_f208, |_, a| {
            assert_eq!(a[1], 0x1001);
            assert_eq!((a[3], a[5]), (2, 2));
            ret(1)
        });
        let s1 = put_cstr(e, b"aa");
        let s2 = put_cstr(e, b"bb");
        vec![0, 0x409, 0x1001, s1, 2, s2, 2, 1252]
    })
    .run()
    .assert_same();

    // 00ee682a: strnicoll_l (count=0, null, count>INT_MAX, name==0 -> strnicmp_l, name!=0 ok & fail)
    Diff::new(entry!(
        0x00ee_682a,
        u::strnicoll_l(Ptr, Ptr, u32, u32) -> i32
    ))
    .family(&crt::CRT)
    .family(&engine_core::typed::leaf::LEAVES)
    .family(&dispatch::DISPATCH)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, case| {
        if !e.mem.is_mapped(0x0127_0000) {
            e.map(0x0127_0000, 0x1000);
        }
        e.mem.set_u32(0x0127_08e0, 2); // ANSI mode in __crtCompareStringA_stat
        let locinfo = e.mem.alloc(0xe0);
        let lower = e.mem.alloc(0x100);
        for c in 0..=0xffu32 {
            e.mem.set_u8(
                lower + c,
                if (c as u8).is_ascii_uppercase() {
                    (c + 0x20) as u8
                } else {
                    c as u8
                },
            );
        }
        e.mem.set_u32(locinfo + 4, 1252);
        e.mem.set_u32(locinfo + 8, 1252);
        e.mem
            .set_u32(locinfo + 0x10, if case.word(0) >= 4 { 0x409 } else { 0 });
        e.mem.set_u32(locinfo + 0xcc, lower);
        install_crt_base(e, locinfo, 0, 1);
        let cmp_ret = if case.word(0) == 5 { 0 } else { 3 };
        ansi_page(e, locinfo, b"1252");
        e.register_double(0x00fd_f208, move |_, _| ret(cmp_ret)); // CompareStringA
        let a = put_cstr(e, b"alpha");
        let b = put_cstr(e, b"ALPHA");
        match case.word(0) {
            0 => vec![a, b, 0, 0],
            1 => vec![0, b, 3, 0],
            2 => vec![a, b, 0x8000_0001, 0],
            3 => vec![a, b, 4, 0],
            4 => vec![a, b, 4, 0],
            _ => vec![a, b, 4, 0],
        }
    })
    .run()
    .assert_same();

    // 00ee62bb: mbsnbicoll_l (count=0, null, count>INT_MAX, single-byte -> strnicoll_l, multibyte ok & fail)
    Diff::new(entry!(
        0x00ee_62bb,
        u::mbsnbicoll_l(Ptr, Ptr, u32, u32) -> i32
    ))
    .family(&crt::CRT)
    .family(&engine_core::typed::leaf::LEAVES)
    .family(&dispatch::DISPATCH)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, case| {
        if !e.mem.is_mapped(0x0127_0000) {
            e.map(0x0127_0000, 0x1000);
        }
        e.mem.set_u32(0x0127_08e0, 2); // ANSI mode in __crtCompareStringA_stat
        let locinfo = e.mem.alloc(0xe0);
        let lower = e.mem.alloc(0x100);
        for c in 0..=0xffu32 {
            e.mem.set_u8(
                lower + c,
                if (c as u8).is_ascii_uppercase() {
                    (c + 0x20) as u8
                } else {
                    c as u8
                },
            );
        }
        e.mem.set_u32(locinfo + 4, 1252);
        e.mem.set_u32(locinfo + 8, 1252);
        e.mem.set_u32(locinfo + 0x10, 0);
        e.mem.set_u32(locinfo + 0xcc, lower);
        let mb = e.mem.alloc(0x20);
        e.mem.set_u32(mb + 4, 932);
        e.mem.set_u32(mb + 8, u32::from(case.word(0) >= 4));
        e.mem.set_u32(mb + 0xc, 0x411);
        install_crt_base(e, locinfo, mb, 1);
        let cmp_ret = if case.word(0) == 5 { 0 } else { 1 };
        ansi_page(e, locinfo, b"932");
        e.register_double(0x00fd_f208, move |_, _| ret(cmp_ret)); // CompareStringA
        let a = put_cstr(e, b"alpha");
        let b = put_cstr(e, b"beta");
        match case.word(0) {
            0 => vec![a, b, 0, 0],
            1 => vec![a, 0, 3, 0],
            2 => vec![a, b, 0x8000_0005, 0],
            3 => vec![a, b, 4, 0],
            4 => vec![a, b, 4, 0],
            _ => vec![a, b, 4, 0],
        }
    })
    .run()
    .assert_same();
}

#[test]
fn unplaced_b_g5_environment_functions() {
    // 00ee6924: findenv (found at index 1, not found returns -2)
    let locale_calls = Rc::new(Cell::new(0usize));
    let cc = locale_calls.clone();
    Diff::new(entry!(0x00ee_6924, u::findenv(u32, Ptr) -> i32))
        .family(&crt::CRT)
        .family(&engine_core::typed::leaf::LEAVES)
        .family(&dispatch::DISPATCH)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(move |e, case| {
            if !e.mem.is_mapped(0x0126_f000) {
                e.map(0x0126_f000, 0x1000);
            }
            let e0 = put_cstr(e, b"FOO=1");
            let e1 = put_cstr(e, b"BAR=2");
            let env = e.mem.alloc(12);
            e.mem.set_u32(env, e0);
            e.mem.set_u32(env + 4, e1);
            e.mem.set_u32(env + 8, 0);
            e.mem.set_u32(0x0126_fdc8, env);
            let loc = e.mem.alloc(0xe0);
            let mb = e.mem.alloc(0x220);
            let (_, ptd) = install_crt_base(e, loc, mb, 0);
            let cc1 = cc.clone();
            e.register_double(0x0e7e_1000, move |_, _| {
                cc1.set(cc1.get() + 1);
                ret(ptd)
            });
            let name = if case.word(0) == 0 {
                put_cstr(e, b"BAR")
            } else {
                put_cstr(e, b"BAZ")
            };
            vec![3, name]
        })
        .run()
        .assert_same();
    assert!(locale_calls.get() >= 4);

    // 00ee6976: copy_environ (null + 2-entry copy)
    let dup_calls = Rc::new(Cell::new(0usize));
    let dc = dup_calls.clone();
    Diff::new(entry!(0x00ee_6976, u::copy_environ(Ptr) -> Ptr))
        .family(&crt::CRT)
        .family(&engine_core::typed::leaf::LEAVES)
        .family(&dispatch::DISPATCH)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(move |e, case| {
            e.register(0x00ed_0d24, |e, a| {
                let p = e.mem.alloc(a[0] * a[1]);
                ret(p)
            });
            let dc1 = dc.clone();
            e.register_double(0x00ec_d1c7, move |e, a| {
                dc1.set(dc1.get() + 1);
                ret(e.mem.alloc(a[0]))
            });
            if case.word(0) == 0 {
                return vec![0];
            }
            let arr = e.mem.alloc(12);
            let text = put_cstr(e, b"A=1");
            e.mem.set_u32(arr, text);
            let text = put_cstr(e, b"B=2");
            e.mem.set_u32(arr + 4, text);
            e.mem.set_u32(arr + 8, 0);
            vec![arr]
        })
        .run()
        .assert_same();
    assert!(dup_calls.get() >= 6);

    // 00ee63c3: wtomb_environ (2 entries -> ok, size=0 -> -1, calloc=0 -> -1, convert=0 -> -1, crtsetenv<0 -> frees)
    Diff::new(entry!(0x00ee_63c3, u::wtomb_environ() -> i32))
        .family(&crt::CRT)
        .family(&engine_core::typed::leaf::LEAVES)
        .family(&dispatch::DISPATCH)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case| {
            let loc = e.mem.alloc(0xe0);
            let mb = e.mem.alloc(0x20);
            install_crt_base(e, loc, mb, 0);
            let e0 = put_cstr(e, b"FOO=old");
            let env = e.mem.alloc(16);
            e.mem.set_u32(env, e0);
            e.mem.set_u32(env + 4, 0);
            e.mem.set_u32(0x0126_fdc8, env);
            e.mem.set_u32(0x0126_fdcc, 0);
            let w0 = put_wstr(e, &[0x41, 0x3d, 0x31]);
            let w1 = put_wstr(e, &[0x42, 0x3d, 0x32]);
            let wenv = e.mem.alloc(12);
            e.mem.set_u32(wenv, w0);
            e.mem.set_u32(wenv + 4, w1);
            e.mem.set_u32(wenv + 8, 0);
            e.mem.set_u32(0x0126_fdd0, wenv);
            let mode = case.word(0);
            e.register_double(0x00fd_f170, move |e, a| {
                if a[5] == 0 {
                    ret(if mode == 1 { 0 } else { 4 })
                } else {
                    if mode == 3 {
                        return ret(0);
                    }
                    // Mode 4 writes a string without '=' so native crtsetenv fails with -1.
                    e.mem
                        .write(a[4], if mode == 4 { b"BAD\0" } else { b"A=1\0" });
                    ret(4)
                }
            });
            e.register_double(0x00ed_0d24, move |e, a| {
                if mode == 2 {
                    ret(0)
                } else {
                    ret(e.mem.alloc(a[0].wrapping_mul(a[1]).max(4)))
                }
            });
            e.register(0x00ed_0dbe, |e, a| {
                let bytes = a[1].wrapping_mul(a[2]).max(4);
                let fresh = e.mem.alloc(bytes);
                if a[0] != 0 {
                    let prev = e.mem.bytes(a[0], bytes.min(16));
                    e.mem.write(fresh, &prev);
                }
                ret(fresh)
            });
            e.register(0x00ec_d291, |_, _| ret(0));
            e.register(0x00fd_f1f4, |_, _| ret(1)); // SetEnvironmentVariableA
            vec![]
        })
        .run()
        .assert_same();

    // 00ee69d0: crtsetenv (null option, invalid string, replace existing, remove existing, add new + primary SetEnv ok/fail, initenv copy)
    Diff::new(entry!(0x00ee_69d0, u::crtsetenv(Ptr, u32) -> i32))
        .family(&crt::CRT)
        .family(&engine_core::typed::leaf::LEAVES)
        .family(&dispatch::DISPATCH)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
        .setup(|e, case| {
            if !e.mem.is_mapped(0x0126_f000) {
                e.map(0x0126_f000, 0x1000);
            }
            install_crt_base(e, 0, 0, 0);
            let e0 = put_cstr(e, b"FOO=old");
            let e1 = put_cstr(e, b"BAR=keep");
            let env = e.mem.alloc(16);
            e.mem.set_u32(env, e0);
            e.mem.set_u32(env + 4, e1);
            e.mem.set_u32(env + 8, 0);
            let mode = case.word(0);
            e.mem.set_u32(0x0126_fdc8, if mode == 6 { 0 } else { env });
            e.mem.set_u32(0x0126_fdcc, 0);
            e.mem.set_u32(0x0126_fdd0, 0);
            // Stubs for overridable allocators + Win32 SetEnvironmentVariableA
            e.register(0x00ec_d291, |_, _| ret(0));
            e.register(0x00ed_0cdf, |e, a| ret(e.mem.alloc(a[0].max(4))));
            e.register(0x00ed_0d24, |e, a| ret(e.mem.alloc((a[0] * a[1]).max(4))));
            e.register(0x00ed_0dbe, |e, a| {
                let bytes = (a[1] * a[2]).max(16);
                let fresh = e.mem.alloc(bytes);
                if a[0] != 0 {
                    let old = e.mem.bytes(a[0], 12);
                    e.mem.write(fresh, &old);
                }
                ret(fresh)
            });
            let loc = e.mem.alloc(0xe0);
            let mb = e.mem.alloc(0x220);
            install_crt_base(e, loc, mb, 0);
            e.register_double(0x00fd_f1f4, move |_, _| ret(u32::from(mode != 5)));

            let opt = e.mem.alloc(4);
            match mode {
                0 => vec![0, 0], // null option
                1 => {
                    let text = put_cstr(e, b"NOEQUALS");
                    e.mem.set_u32(opt, text);
                    vec![opt, 0]
                }
                2 => {
                    let text = put_cstr(e, b"FOO=new");
                    e.mem.set_u32(opt, text);
                    vec![opt, 1] // replace existing + SetEnvironmentVariableA ok
                }
                3 => {
                    let text = put_cstr(e, b"FOO=");
                    e.mem.set_u32(opt, text);
                    vec![opt, 1] // remove existing + shrink
                }
                4 => {
                    let text = put_cstr(e, b"NEW=val");
                    e.mem.set_u32(opt, text);
                    vec![opt, 1] // add new + grow
                }
                5 => {
                    let text = put_cstr(e, b"NEW=val");
                    e.mem.set_u32(opt, text);
                    vec![opt, 1] // SetEnvironmentVariableA fails -> EILSEQ
                }
                _ => {
                    let text = put_cstr(e, b"FIRST=1");
                    e.mem.set_u32(opt, text);
                    vec![opt, 0] // empty environ allocates initial arrays
                }
            }
        })
        .run()
        .assert_same();
}
