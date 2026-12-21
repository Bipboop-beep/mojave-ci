//! Differential tests for the 6 Bink movie draw functions in `engine_typed::draw::unplaced_b_g5`.

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::draw::{self, unplaced_b_g5 as u};
use engine_typed::{crt, dispatch};
use std::cell::Cell;
use std::rc::Rc;

const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];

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

fn map_page(e: &mut Engine, addr: u32) {
    let p = addr & !0xfff;
    if !e.mem.is_mapped(p) {
        e.map(p, 0x1000);
    }
}

fn make_obj_with_vt(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
    let vt = e.mem.alloc(0x200);
    for &(off, addr) in slots {
        e.mem.set_u32(vt + off, addr);
    }
    let obj = e.mem.alloc(0x40);
    e.mem.set_u32(obj, vt);
    obj
}

#[test]
fn unplaced_b_g5_bink_textures() {
    // 00ebf7d0: create_bink_tile_texture (ok first try, retry dynamic=0/1, retry fail, lock fail)
    let lock_calls = Rc::new(Cell::new(0usize));
    let lc = lock_calls.clone();
    Diff::new(entry!(
        0x00eb_f7d0,
        u::create_bink_tile_texture(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .family(&draw::DRAW)
    .family(&crt::CRT)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .setup(move |e, case| {
        map_page(e, 0x0126_f000);
        let mode = case.word(0);
        e.mem.set_u8(0x0126_f0d0, u8::from(mode == 2));
        let surface_buf = e.mem.alloc(0x100);
        e.mem.write(surface_buf, &[0x6b; 0x100]);
        let tex = make_obj_with_vt(e, &[(0x4c, 0x00ff_7010), (0x50, 0x00ff_7014)]);
        let tries = Rc::new(Cell::new(0u32));
        e.register_double(0x00ff_7000, move |e, a| {
            let t = tries.get();
            tries.set(t + 1);
            if mode == 3 {
                return ret(0x8876_086c);
            }
            if (mode == 1 || mode == 2) && t == 0 {
                return ret(0x8876_086c);
            }
            e.mem.set_u32(a[7], tex);
            ret(0)
        });
        let lc1 = lc.clone();
        e.register_double(0x00ff_7010, move |e, a| {
            lc1.set(lc1.get() + 1);
            if mode == 4 {
                return ret(0x8876_086c);
            }
            if mode == 5 {
                // A short aliased row clears the pitch itself before advancing.
                e.mem.set_u32(a[2], 4);
                e.mem.set_u32(a[2] + 4, a[2]);
                e.mem.set_u32(surface_buf, a[2]);
                return ret(0);
            }
            e.mem.set_u32(a[2], 0x20); // pitch
            e.mem.set_u32(a[2] + 4, surface_buf);
            ret(0)
        });
        e.register_double(0x00ff_7014, move |e, _| {
            if mode == 5 {
                let rect = e.mem.u32(surface_buf);
                assert_eq!(e.mem.u32(rect + 4), rect);
            }
            ret(0)
        });
        let dev = make_obj_with_vt(e, &[(0x5c, 0x00ff_7000)]);
        match mode {
            5 => vec![dev, 21, 0x40, 4, 1, 2],
            6 => vec![dev, 21, 0x40, 4, 5, 0],
            _ => vec![dev, 21, 0x40, 4, 5, 4],
        }
    })
    .run()
    .assert_same();
    assert!(lock_calls.get() > 0);

    // 00ebf8e0: create_bink_texture_set (alloc fail, full + right + bottom + corner tiles, partial tile fail releasing previous)
    let tile_calls = Rc::new(Cell::new(0usize));
    let tc = tile_calls.clone();
    let released = Rc::new(Cell::new(0));
    let count = released.clone();
    Diff::new(entry!(
        0x00eb_f8e0,
        u::create_bink_texture_set(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .family(&draw::DRAW)
    .family(&crt::CRT)
    .family(&dispatch::DISPATCH)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(move |e, case| {
        let mode = case.word(0);
        e.register_double(0x00aa_3e40, move |e, a| {
            if mode == 0 {
                return ret(0);
            }
            let p = e.mem.alloc(a[1]);
            e.mem.write(p, &vec![0x6b; a[1] as usize]);
            ret(p)
        });
        e.register(0x00aa_4060, |e, a| {
            e.mem.set_u32(a[1], 0xfdfe_4060);
            ret(0)
        });
        let rc = count.clone();
        e.register_double(0x00ff_7020, move |_, _| {
            rc.set(rc.get() + 1);
            ret(0)
        }); // texture Release (+0x8)
        e.register(0x00ff_7024, |e, a| {
            // texture LockRect (+0x4c)
            let bits = e.mem.alloc(0x1000);
            e.mem.set_u32(a[2], 0x80);
            e.mem.set_u32(a[2] + 4, bits);
            ret(0)
        });
        e.register(0x00ff_7028, |_, _| ret(0)); // texture UnlockRect (+0x50)
        let idx = Rc::new(Cell::new(0u32));
        let tc1 = tc.clone();
        e.register_double(0x00ff_702c, move |e, a| {
            // device CreateTexture (+0x5c)
            tc1.set(tc1.get() + 1);
            let k = idx.get();
            idx.set(k + 1);
            if mode == 2 && matches!(k, 3 | 4) {
                return ret(0x8876_086c);
            }
            let tex = make_obj_with_vt(
                e,
                &[(8, 0x00ff_7020), (0x4c, 0x00ff_7024), (0x50, 0x00ff_7028)],
            );
            e.mem.set_u32(a[7], tex);
            ret(0)
        });
        let device = make_obj_with_vt(e, &[(0x5c, 0x00ff_702c)]);
        // width=70, height=50, tile=32 -> 2x1 full + right remainder + bottom remainder + corner = 6 tiles
        let (width, height) = match mode {
            3 => (64, 32),
            4 => (64, 50),
            5 => (70, 32),
            _ => (70, 50),
        };
        vec![device, width, height, 4, 32, 21]
    })
    .run()
    .assert_same();
    // mode 1 and mode 2 each create 6 tiles across at least 2 engines
    assert!(tile_calls.get() >= 24);
    assert!(released.get() >= 10);
}

#[test]
fn unplaced_b_g5_bink_quad_outlines_and_wireframe() {
    // 00ec0280: draw_bink_quad across all 5 x87 control words with fractional asymmetric floats
    Diff::new(entry!(
        0x00ec_0280,
        u::draw_bink_quad(u32, f32, f32, f32, f32, i32, i32)
    ))
    .family(&draw::DRAW)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[
        Input::Of(&[1.375f32.to_bits(), (-13.125f32).to_bits(), 0x7f80_0123]),
        Input::Of(&[2.625f32.to_bits(), (-7.333_333_5f32).to_bits()]),
        Input::Of(&[0.371_25f32.to_bits(), 1.777_777_8f32.to_bits()]),
    ])
    .setup(|e, case| {
        map_page(e, 0x011f_4000);
        let log = e.mem.alloc(0x100);
        e.mem.set_u32(log, 0);
        e.register_double(0x00ff_7100, move |e, a| {
            let n = e.mem.u32(log);
            e.mem
                .set_u32(log + 4 + 4 * n, a[0] ^ a.get(1).copied().unwrap_or(0));
            e.mem.set_u32(log, n + 1);
            ret(0)
        });
        e.register(0x00ff_7104, |e, a| {
            e.mem.set_u32(a[1], 0x55aa_1234);
            ret(0)
        });
        let vertex_copy = e.mem.alloc(0x60);
        e.register_double(0x00ff_7108, move |e, a| {
            // Read vertices block so Diff checks every vertex float bit
            let bytes = e.mem.bytes(a[3], 0x60);
            e.mem.write(vertex_copy, &bytes);
            ret(0)
        });
        let rstate = make_obj_with_vt(
            e,
            &[
                (0x7c, 0x00ff_7100),
                (0x8c, 0x00ff_7100),
                (0x94, 0x00ff_7100),
            ],
        );
        let holder = e.mem.alloc(0x900);
        e.mem.set_u32(holder + 0x8b8, rstate);
        e.mem.set_u32(0x011f_4748, holder);
        let dev = make_obj_with_vt(
            e,
            &[
                (0x14c, 0x00ff_7108),
                (0x15c, 0x00ff_7100),
                (0x160, 0x00ff_7104),
                (0x164, 0x00ff_7100),
            ],
        );
        vec![
            dev,
            case.word(0),
            case.word(1),
            case.word(2),
            0.618_033_9f32.to_bits(),
            17,
            13,
        ]
    })
    .run()
    .assert_same();

    // 00ec0720: draw_bink_tile_wireframe across all 5 x87 control words
    Diff::new(entry!(
        0x00ec_0720,
        u::draw_bink_tile_wireframe(u32, u32, u32, u32, u32, i32, i32)
    ))
    .family(&draw::DRAW)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[
        Input::Of(&[3.141_592_7f32.to_bits(), (-11.375f32).to_bits()]),
        Input::Of(&[0.773_125f32.to_bits(), 1.333_333_4f32.to_bits()]),
    ])
    .setup(|e, case| {
        let out = e.mem.alloc(0x120);
        e.mem.write(out, &[0x6b; 0x120]);
        e.register(0x00ff_7110, |_, _| ret(0));
        e.register_double(0x00ff_7114, move |e, a| {
            let verts = e.mem.bytes(a[3], 0x120);
            e.mem.write(out, &verts);
            ret(0)
        });
        let dev = make_obj_with_vt(
            e,
            &[
                (0x10c, 0x00ff_7110),
                (0x14c, 0x00ff_7114),
                (0x164, 0x00ff_7110),
                (0x170, 0x00ff_7110),
            ],
        );
        vec![
            dev,
            case.word(0),
            (-2.718_281_7f32).to_bits(),
            case.word(1),
            0.414_213_57f32.to_bits(),
            9,
            7,
        ]
    })
    .run()
    .assert_same();

    // 00ec0550: draw_bink_tile_outlines (2x2 full + right + bottom + corner = 9 tiles across all 5 control words)
    let wf_calls = Rc::new(Cell::new(0usize));
    let wc = wf_calls.clone();
    Diff::new(entry!(
        0x00ec_0550,
        u::draw_bink_tile_outlines(Ptr, u32, u32, u32, u32)
    ))
    .family(&draw::DRAW)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(move |e, case| {
        let wc1 = wc.clone();
        e.register(0x00ff_7120, |_, _| ret(0));
        let sink = e.mem.alloc(9 * 0x120 + 4);
        e.mem.set_u32(sink, 0);
        e.register_double(0x00ff_7124, move |e, a| {
            let at = e.mem.u32(sink);
            let bytes = e.mem.bytes(a[3], 0x120);
            e.mem.write(sink + 4 + at * 0x120, &bytes);
            e.mem.set_u32(sink, at + 1);
            wc1.set(wc1.get() + 1);
            ret(0)
        });
        let device = make_obj_with_vt(
            e,
            &[
                (0x10c, 0x00ff_7120),
                (0x14c, 0x00ff_7124),
                (0x164, 0x00ff_7120),
                (0x170, 0x00ff_7120),
            ],
        );
        let frame = e.mem.alloc(0x50);
        e.mem.set_u32(frame, device);
        e.mem.set_u32(frame + 0x24, 2); // columns
        e.mem.set_u32(frame + 0x28, 2); // rows
        e.mem
            .set_u32(frame + 0x2c, if case.word(0) == 0 { 16 } else { 0 }); // right rem
        e.mem
            .set_u32(frame + 0x30, if case.word(0) == 0 { 8 } else { 0 }); // bottom rem
        e.mem.set_u32(frame + 0x3c, 32); // tile size
        vec![
            frame,
            1.333_333_4f32.to_bits(),
            (-2.625f32).to_bits(),
            0.371_25f32.to_bits(),
            0.719_125f32.to_bits(),
        ]
    })
    .run()
    .assert_same();
    // case 0: 9 tiles; case 1: 4 tiles -> 13 tiles x 5 control words x >=2 engines = >=130
    assert!(wf_calls.get() >= 130);
}

#[test]
fn unplaced_b_g5_open_bink_movie() {
    // 00ec0ac0: open_bink_movie (empty name, find_path ok vs fallback video folder, stat preload vs force_preload, other thread, BinkOpen fail quiet=0/1)
    Diff::new(entry!(
        0x00ec_0ac0,
        u::open_bink_movie(Ptr, u32, u32, u32, u32) -> u8
    ))
    .family_with_doubles(&draw::DRAW)
    .family_with_doubles(&crt::CRT)
    .family_with_doubles(&dispatch::DISPATCH)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8])])
    .setup(|e, case| {
        map_page(e, 0x0126_f000);
        map_page(e, 0x010f_1000);
        let folder = b"Data\\Video\\\0";
        e.mem.write(0x010f_1ba8, folder);
        e.mem
            .write(0x010f_1b88, b"Could not open %s for playback.\0");
        e.mem.set_u32(0x0126_fad8, 4096);

        let mode = case.word(0);
        let mgr = make_obj_with_vt(
            e,
            &[
                (0x14, 0x00ff_7200),
                (0x18, 0x00ff_7200),
                (0x3c, 0x00ff_7204),
            ],
        );
        e.mem.set_u32(0x0126_fac4, mgr);
        e.register(0x00ff_7200, |_, _| ret(0));
        e.register_double(0x00ff_7204, move |_, _| ret(if mode == 3 { 99 } else { 7 }));
        e.register(0x00fd_f1d0, |_, _| ret(7));
        e.register_double(0x00ec_2df0, move |e, a| {
            if mode == 1 {
                e.mem.write(a[2], b"found.bik\0");
                ret(1)
            } else {
                ret(0)
            }
        });
        e.register_double(0x00ec_923c, move |e, a| {
            if mode == 6 {
                return ret(u32::MAX);
            }
            e.mem
                .set_i32(a[1] + 0x14, if mode >= 7 { 8192 } else { 2048 });
            ret(0)
        });
        e.register_double(0x00fd_f3b8, move |_, a| {
            assert_eq!(a[1] & 0x2000 != 0, matches!(mode, 1 | 2 | 3 | 8));
            ret(if mode >= 4 { 0 } else { 0x5555_aaaa })
        });
        e.register(0x005b_5e40, |_, _| ret(0));
        e.register(0x00ec_1a00, |_, _| ret(0));

        let this = e.mem.alloc(0x30);
        e.mem.write(this, &[0x6b; 0x30]);
        let name = if mode == 0 {
            put_cstr(e, b"")
        } else {
            put_cstr(e, b"intro.bik")
        };
        match mode {
            0 => vec![this, name, 0, 0, 0], // empty name
            1 => vec![this, name, 0, 1, 0], // find_path=true, check_size=1
            2 => vec![this, name, 0, 0, 1], // fallback path, force_preload=1
            3 => vec![this, name, 0, 1, 0], // other thread -> flag 0x8000000 + 00ec1a00
            4 => vec![this, name, 0, 0, 0], // BinkOpen fail, quiet=0 -> debug_print
            6 | 7 => vec![this, name, 1, 1, 0],
            8 => vec![this, name, 1, 1, 1],
            _ => vec![this, name, 1, 0, 0], // BinkOpen fail, quiet=1 -> silent
        }
    })
    .run()
    .assert_same();
}
