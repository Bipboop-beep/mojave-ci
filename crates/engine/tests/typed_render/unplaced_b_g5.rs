//! Differential tests for the 20 render/DX9/texture-stage functions in
//! `engine_typed::render::unplaced_b_g5`.

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::render::{self, unplaced_b_g5 as u};
use engine_typed::{cell_refs, crt, dispatch, forms, nimain, scene, shader};
use std::cell::Cell;
use std::rc::Rc;

const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn map_page(e: &mut Engine, addr: u32) {
    let p = addr & !0xfff;
    if !e.mem.is_mapped(p) {
        e.map(p, 0x1000);
    }
}

fn make_obj_vt(e: &mut Engine, slots: &[(u32, u32)], size: u32) -> u32 {
    let vt = e.mem.alloc(0x240);
    for &(off, addr) in slots {
        e.mem.set_u32(vt + off, addr);
    }
    let obj = e.mem.alloc(size.max(0x40));
    e.mem.set_u32(obj, vt);
    obj
}

fn make_pixel_data(e: &mut Engine, sizes: &[(u32, u32)], format_kind: i32, stride: u32) -> u32 {
    let pd = e.mem.alloc(0x80);
    let n = sizes.len() as u32;
    let widths = e.mem.alloc(4 * n + 4);
    let heights = e.mem.alloc(4 * n + 4);
    let offsets = e.mem.alloc(4 * n + 4);
    let mut off = 0u32;
    for (i, &(w, h)) in sizes.iter().enumerate() {
        e.mem.set_u32(widths + 4 * i as u32, w);
        e.mem.set_u32(heights + 4 * i as u32, h);
        e.mem.set_u32(offsets + 4 * i as u32, off);
        off += (w * h * stride).max(16);
    }
    e.mem.set_u32(offsets + 4 * n, off);
    let pixels = e.mem.alloc(off.max(32) * 2);
    for i in 0..off.max(32) {
        e.mem.set_u8(pixels + i, (i.wrapping_mul(37) ^ 0x5a) as u8);
    }
    e.mem.set_i32(pd + 0x0c, format_kind);
    e.mem.set_u32(pd + 0x50, pixels);
    e.mem.set_u32(pd + 0x54, widths);
    e.mem.set_u32(pd + 0x58, heights);
    e.mem.set_u32(pd + 0x5c, offsets);
    e.mem.set_u32(pd + 0x60, n);
    e.mem.set_u32(pd + 0x64, stride);
    e.mem.set_u32(pd + 0x68, 7);
    e.mem.set_u32(pd + 0x6c, 1);
    pd
}

fn make_persistent_data(e: &mut Engine, sizes: &[(u32, u32)], kind: i32, stride: u32) -> u32 {
    let pd = e.mem.alloc(0xa0);
    let n = sizes.len() as u32;
    let widths = e.mem.alloc(4 * n + 4);
    let heights = e.mem.alloc(4 * n + 4);
    let offsets = e.mem.alloc(4 * n + 4);
    let mut off = 0u32;
    for (i, &(w, h)) in sizes.iter().enumerate() {
        e.mem.set_u32(widths + 4 * i as u32, w);
        e.mem.set_u32(heights + 4 * i as u32, h);
        e.mem.set_u32(offsets + 4 * i as u32, off);
        off += (w * h * stride).max(16);
    }
    e.mem.set_u32(offsets + 4 * n, off);
    let pixels = e.mem.alloc(off.max(32) * 2);
    for i in 0..off.max(32) {
        e.mem.set_u8(pixels + i, (i.wrapping_mul(19) ^ 0xa3) as u8);
    }
    e.mem.set_i32(pd + 0x18, kind);
    e.mem.set_u32(pd + 0x60, pixels);
    e.mem.set_u32(pd + 0x64, widths);
    e.mem.set_u32(pd + 0x68, heights);
    e.mem.set_u32(pd + 0x6c, offsets);
    e.mem.set_u32(pd + 0x74, n);
    e.mem.set_u32(pd + 0x78, stride);
    e.mem.set_u32(pd + 0x7c, 1);
    pd
}

fn install_ni_allocator(e: &mut Engine, oom: bool) {
    map_page(e, 0x011f_6000);
    e.register_double(0x00ff_8200, move |e, a| {
        if oom {
            ret(0)
        } else {
            let n = e.mem.u32(a[1]).min(0x400).max(4);
            ret(e.mem.alloc(n))
        }
    });
    e.register(0x00ff_8204, |_, _| ret(0));
    let alloc = make_obj_vt(e, &[(4, 0x00ff_8200), (8, 0x00ff_8204)], 0x20);
    let holder = e.mem.alloc(4);
    e.mem.set_u32(holder, alloc);
    e.mem.set_u32(0x011f_6080, holder);
}

fn make_mock_surface(e: &mut Engine, unlock_counter: Option<Rc<Cell<usize>>>) -> u32 {
    let bits = e.mem.alloc(0x800);
    e.register(0x00ff_8210, |_, _| ret(0)); // Release (+8)
    e.register(0x00ff_8214, |e, a| {
        // GetDesc (+0x30)
        e.mem.set_u32(a[1], 21); // D3DFMT_A8R8G8B8
        e.mem.set_u32(a[1] + 0x18, 16);
        e.mem.set_u32(a[1] + 0x1c, 16);
        ret(0)
    });
    e.register_double(0x00ff_8218, move |e, a| {
        // LockRect (+0x34)
        e.mem.set_u32(a[1], 64); // pitch
        e.mem.set_u32(a[1] + 4, bits);
        ret(0)
    });
    e.register_double(0x00ff_821c, move |_, _| {
        // UnlockRect (+0x38)
        if let Some(c) = &unlock_counter {
            c.set(c.get() + 1);
        }
        ret(0)
    });
    make_obj_vt(
        e,
        &[
            (0x08, 0x00ff_8210),
            (0x30, 0x00ff_8214),
            (0x34, 0x00ff_8218),
            (0x38, 0x00ff_821c),
        ],
        0x20,
    )
}

#[test]
fn unplaced_b_g5_source_texture_surfaces_and_copies() {
    // 00e68010: source_texture_create_surf (pow2, non-pow2 caps, skip levels halving odd sizes, dynamic vs managed, create fail)
    Diff::new(entry!(
        0x00e6_8010,
        u::source_texture_create_surf(Ptr, Ptr) -> bool
    ))
    .family(&render::RENDER)
    .family_with_doubles(&crt::CRT)
    .family_with_doubles(&shader::SHADER)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, case| {
        map_page(e, 0x0126_e000);
        map_page(e, 0x0126_f000);
        let mode = case.word(0);
        e.mem.set_u32(0x0126_efc0, if mode == 1 { 2 } else { 0 });
        e.mem.set_u8(0x0126_f0d0, u8::from(mode == 2));
        e.register(0x00e7_bd20, |_, _| ret(21));
        e.register(0x00e8_9d50, |_, a| ret(a[0] ^ 0xffff_0000));
        e.register(0x00a2_9680, |_, _| ret(0));
        e.register_double(0x00ff_8000, move |_, _| {
            ret(if mode == 2 { 0x8 } else { 0 })
        }); // renderer caps
        e.register_double(0x00ff_8004, move |e, a| {
            if mode == 3 {
                return ret(0x8876_086c);
            }
            e.mem.set_u32(a[7], if mode == 5 { 0 } else { 0x5555_0001 });
            ret(0)
        });
        let dev = make_obj_vt(e, &[(0x5c, 0x00ff_8004)], 0x40);
        let rend = make_obj_vt(e, &[(0xa0, 0x00ff_8000)], 0x300);
        e.mem.set_u32(rend + 0x288, dev);
        let this = e.mem.alloc(0x84);
        e.mem.write(this, &[0x6b; 0x84]);
        e.mem.set_u32(this + 0x60, rend);
        let pd = if matches!(mode, 2 | 4) {
            make_pixel_data(e, &[(15, 9), (8, 5), (4, 3)], 1, 4)
        } else {
            make_pixel_data(e, &[(16, 8), (8, 4), (4, 2)], 1, 4)
        };
        vec![this, pd]
    })
    .run()
    .assert_same();

    // 00e68150: copy_pixel_data_to_surface_level (exact pitch, mismatched pitch row loop, DXT1, DXT5, desc/lock fail)
    Diff::new(entry!(
        0x00e6_8150,
        u::copy_pixel_data_to_surface_level(Ptr, u32, Ptr, u32)
    ))
    .family(&render::RENDER)
    .family_with_doubles(&crt::CRT)
    .family_with_doubles(&shader::SHADER)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .setup(|e, case| {
        let mode = case.word(0);
        e.register(0x00e8_9d50, |_, a| ret(a[0]));
        e.register(0x00a2_9680, |_, _| ret(0));
        let dst = e.mem.alloc(0x200);
        e.mem.write(dst, &[0x6b; 0x200]);
        e.register_double(0x00ff_8010, move |e, a| {
            if mode == 4 {
                return ret(0x8876_086c);
            }
            e.mem
                .set_u32(a[1], if mode == 2 { 0x3154_5844 } else { 0x3554_5844 });
            e.mem.set_u32(a[1] + 0x1c, 8);
            ret(0)
        });
        e.register_double(0x00ff_8014, move |e, a| {
            if mode == 5 {
                return ret(0x8876_086c);
            }
            e.mem.set_u32(
                a[1],
                match mode {
                    0 => 16,
                    6 => 7,
                    _ => 24,
                },
            ); // pitch
            e.mem.set_u32(a[1] + 4, dst);
            ret(0)
        });
        e.register(0x00ff_8018, |_, _| ret(0));
        let surf = make_obj_vt(
            e,
            &[
                (0x30, 0x00ff_8010),
                (0x34, 0x00ff_8014),
                (0x38, 0x00ff_8018),
            ],
            0x40,
        );
        let kind = match mode {
            2 => 4, // DXT1
            3 => 6, // DXT5
            _ => 1,
        };
        let pd = make_pixel_data(e, &[(8, 4), (4, 2)], kind, 2);
        vec![pd, u32::from(mode == 7), surf, 0]
    })
    .run()
    .assert_same();

    // 00e682b0: source_texture_create_surf_persistent
    Diff::new(entry!(
        0x00e6_82b0,
        u::source_texture_create_surf_persistent(Ptr, Ptr, u32) -> bool
    ))
    .family(&render::RENDER)
    .family_with_doubles(&crt::CRT)
    .family_with_doubles(&shader::SHADER)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        map_page(e, 0x0126_e000);
        map_page(e, 0x0126_f000);
        let mode = case.word(0);
        e.mem
            .set_u32(0x0126_efc0, if matches!(mode, 1 | 3) { 1 } else { 0 });
        e.mem.set_u8(0x0126_f0d0, 0);
        e.register(0x00e8_9d50, |_, a| ret(a[0]));
        e.register(0x00a2_9680, |_, _| ret(0));
        e.register_double(0x00ff_8020, move |_, _| ret(if mode == 3 { 8 } else { 0 }));
        e.register_double(0x00ff_8024, move |e, a| {
            if mode == 2 {
                return ret(0x8876_086c);
            }
            e.mem.set_u32(a[7], 0x7777_0001);
            ret(0)
        });
        let dev = make_obj_vt(e, &[(0x5c, 0x00ff_8024)], 0x40);
        let rend = make_obj_vt(e, &[(0xa0, 0x00ff_8020)], 0x300);
        e.mem.set_u32(rend + 0x288, dev);
        let this = e.mem.alloc(0x84);
        e.mem.write(this, &[0x6b; 0x84]);
        e.mem
            .set_u32(this + 0x0c, if matches!(mode, 1 | 3) { 9 } else { 16 });
        e.mem
            .set_u32(this + 0x10, if matches!(mode, 1 | 3 | 4) { 7 } else { 8 });
        e.mem.set_u32(this + 0x60, rend);
        let pd = make_persistent_data(e, &[(16, 8), (8, 4)], 1, 2);
        vec![this, pd, 21]
    })
    .run()
    .assert_same();

    // 00e683d0: copy_persistent_data_to_surface_level
    Diff::new(entry!(
        0x00e6_83d0,
        u::copy_persistent_data_to_surface_level(Ptr, u32, Ptr, u32)
    ))
    .family(&render::RENDER)
    .family_with_doubles(&crt::CRT)
    .family_with_doubles(&shader::SHADER)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .setup(|e, case| {
        let mode = case.word(0);
        e.register(0x00e8_9d50, |_, a| ret(a[0]));
        e.register(0x00a2_9680, |_, _| ret(0));
        let dst = e.mem.alloc(0x200);
        e.mem.write(dst, &[0x6b; 0x200]);
        e.register_double(0x00ff_8030, move |e, a| {
            if mode == 3 {
                return ret(0x8876_086c);
            }
            e.mem
                .set_u32(a[1], if mode == 2 { 0x3154_5844 } else { 21 });
            e.mem.set_u32(a[1] + 0x1c, 8);
            ret(0)
        });
        e.register_double(0x00ff_8034, move |e, a| {
            if mode == 4 {
                return ret(0x8876_086c);
            }
            e.mem.set_u32(
                a[1],
                match mode {
                    0 => 16,
                    5 => 7,
                    _ => 24,
                },
            );
            e.mem.set_u32(a[1] + 4, dst);
            ret(0)
        });
        e.register(0x00ff_8038, |_, _| ret(0));
        let surf = make_obj_vt(
            e,
            &[
                (0x30, 0x00ff_8030),
                (0x34, 0x00ff_8034),
                (0x38, 0x00ff_8038),
            ],
            0x40,
        );
        let pd = make_persistent_data(
            e,
            &[(8, 4)],
            match mode {
                2 => 4,
                6 => 6,
                _ => 1,
            },
            2,
        );
        vec![pd, 0, surf, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn unplaced_b_g5_source_texture_init_update_load_and_create() {
    // 00e68530: source_texture_init_from_d3d (2D, cube, volume, other type, palettized P8 fail, GetLevelDesc fail)
    Diff::new(entry!(
        0x00e6_8530,
        u::source_texture_init_from_d3d(Ptr, Ptr) -> bool
    ))
    .family(&render::RENDER)
    .family(&nimain::NIMAIN)
    .family_with_doubles(&shader::SHADER)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .setup(|e, case| {
        let mode = case.word(0);
        e.register(0x00e7_c1e0, |e, a| {
            e.mem.set_u8(a[1] + 1, 32); // 32 bpp
            ret(0)
        });
        e.register_double(0x00ff_8040, move |_, _| {
            ret(match mode {
                0 | 4 | 5 | 6 | 7 => 3, // 2D
                1 => 5,                 // cube
                2 => 4,                 // volume
                _ => 7,                 // other
            })
        });
        e.register_double(0x00ff_8044, move |_, _| ret(if mode == 7 { 0 } else { 2 })); // 2 levels
        e.register_double(0x00ff_8048, move |e, a| {
            if mode == 5 {
                return ret(0x8876_086c);
            }
            let lvl = a[1];
            let desc = a[2];
            e.mem.set_u32(
                desc,
                match mode {
                    4 => 0x29,
                    6 => 0x28,
                    _ => 21,
                },
            );
            if mode == 2 {
                e.mem.set_u32(desc + 0x10, 8 >> lvl);
                e.mem.set_u32(desc + 0x14, 4 >> lvl);
                e.mem.set_u32(desc + 0x18, 2);
            } else {
                e.mem.set_u32(desc + 0x18, 8 >> lvl);
                e.mem.set_u32(desc + 0x1c, 4 >> lvl);
            }
            ret(0)
        });
        let tex = make_obj_vt(
            e,
            &[
                (0x28, 0x00ff_8040),
                (0x34, 0x00ff_8044),
                (0x44, 0x00ff_8048),
            ],
            0x40,
        );
        let this = e.mem.alloc(0x84);
        e.mem.write(this, &[0x6b; 0x84]);
        vec![this, tex]
    })
    .run()
    .assert_same();

    // 00e68870 & 00e68920: copy_to_surface & copy_persistent_to_surface (multi-level loop, cube/vol skip, GetSurfaceLevel fail)
    let copy_calls = Rc::new(Cell::new(0usize));
    let cc = copy_calls.clone();
    Diff::new(entry!(
        0x00e6_8870,
        u::source_texture_copy_to_surface(Ptr, Ptr)
    ))
    .family(&render::RENDER)
    .family_with_doubles(&crt::CRT)
    .family_with_doubles(&shader::SHADER)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(move |e, case| {
        let mode = case.word(0);
        e.register(0x00e8_9d50, |_, a| ret(a[0]));
        e.register(0x00a2_9680, |_, _| ret(0));
        let cc1 = cc.clone();
        e.register_double(0x00ff_8050, move |_, _| {
            ret(match mode {
                1 => 5,
                4 => 4,
                _ => 3,
            })
        });
        e.register_double(0x00ff_8054, move |e, a| {
            if mode == 2 && a[1] == 1 {
                return ret(0x8876_086c);
            }
            let s = make_mock_surface(e, Some(cc1.clone()));
            e.mem.set_u32(a[2], s);
            ret(0)
        });
        let tex = make_obj_vt(e, &[(0x28, 0x00ff_8050), (0x48, 0x00ff_8054)], 0x40);
        let this = e.mem.alloc(0x84);
        e.mem.set_u32(this + 0x64, if mode == 3 { 0 } else { tex });
        e.mem.set_u32(this + 0x78, if mode == 5 { 3 } else { 1 }); // 1 skipped
        let pd = make_pixel_data(e, &[(16, 16), (8, 8), (4, 4)], 1, 2);
        vec![this, pd]
    })
    .run()
    .assert_same();
    assert!(copy_calls.get() >= 6);

    Diff::new(entry!(
        0x00e6_8920,
        u::source_texture_copy_persistent_to_surface(Ptr, Ptr)
    ))
    .family(&render::RENDER)
    .family_with_doubles(&crt::CRT)
    .family_with_doubles(&shader::SHADER)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, case| {
        let mode = case.word(0);
        e.register(0x00e8_9d50, |_, a| ret(a[0]));
        e.register(0x00a2_9680, |_, _| ret(0));
        e.register_double(0x00ff_8060, move |_, _| {
            ret(match mode {
                1 => 4,
                3 => 5,
                _ => 3,
            })
        });
        e.register_double(0x00ff_8064, move |e, a| {
            if mode == 2 {
                return ret(0x8876_086c);
            }
            let s = make_mock_surface(e, None);
            e.mem.set_u32(a[2], s);
            ret(0)
        });
        let tex = make_obj_vt(e, &[(0x28, 0x00ff_8060), (0x48, 0x00ff_8064)], 0x40);
        let this = e.mem.alloc(0x84);
        e.mem.set_u32(this + 0x64, if mode == 4 { 0 } else { tex });
        e.mem.set_u32(this + 0x68, 3);
        e.mem.set_u32(this + 0x78, if mode == 5 { 3 } else { 1 });
        let pd = make_persistent_data(e, &[(16, 16), (8, 8), (4, 4)], 1, 2);
        vec![this, pd]
    })
    .run()
    .assert_same();

    // 00e689d0: source_texture_update (replacement skip, unchanged skip, palette + pixel rev changed -> convert + copy)
    Diff::new(entry!(0x00e6_89d0, u::source_texture_update(Ptr)))
        .family(&render::RENDER)
        .family(&crt::CRT)
        .family(&shader::SHADER)
        .family_with_doubles(&dispatch::DISPATCH)
        .family_with_doubles(&nimain::NIMAIN)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, case| {
            map_page(e, 0x011f_4000);
            let mode = case.word(0);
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
            e.register(0x00a5_f860, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                ret(a[0])
            });
            e.register(0x00ff_806c, |_, _| ret(3));
            e.register(0x00ff_806e, |e, a| {
                let s = make_mock_surface(e, None);
                e.mem.set_u32(a[2], s);
                ret(0)
            });
            let d3d_tex = make_obj_vt(e, &[(0x28, 0x00ff_806c), (0x48, 0x00ff_806e)], 0x40);
            let conv_out = make_pixel_data(e, &[(8, 8)], 1, 4);
            e.mem.set_u32(conv_out + 4, 2);
            e.register_double(0x00ff_8070, move |_, _| ret(conv_out));
            let conv = make_obj_vt(e, &[(0x14, 0x00ff_8070)], 0x20);
            e.mem.set_u32(0x011f_4a7c, conv);

            let pal = e.mem.alloc(0x20);
            e.mem.set_u32(pal + 0x10, 99);
            let pd = make_pixel_data(e, &[(8, 8)], 1, 4);
            e.mem.set_u32(pd + 0x4c, if mode == 4 { 0 } else { pal });
            e.mem
                .set_u32(pd + 0x68, if matches!(mode, 1 | 5) { 5 } else { 8 });
            let src_tex = e.mem.alloc(0x50);
            e.mem
                .set_u32(src_tex + 0x3c, if mode == 3 { 0 } else { pd });
            let this = e.mem.alloc(0x84);
            e.mem.set_u32(this + 0x08, src_tex);
            e.mem.set_u32(this + 0x64, d3d_tex);
            e.mem.set_u8(this + 0x6c, u8::from(mode == 0));
            e.mem
                .set_u32(this + 0x74, if matches!(mode, 1 | 5) { pal } else { 0 });
            e.mem.set_u32(this + 0x7c, 5);
            e.mem.set_u32(this + 0x80, if mode == 1 { 99 } else { 1 });
            vec![this]
        })
        .run()
        .assert_same();

    // 00e68a80: source_texture_load_binary (DDS + DXT1 mip drop, cube, volume, bump reject, bad extension, null renderer)
    Diff::new(entry!(
        0x00e6_8a80,
        u::source_texture_load_binary(Ptr, Ptr, Ptr, Ptr, Ptr) -> bool
    ))
    .family(&render::RENDER)
    .family_with_doubles(&crt::CRT)
    .family_with_doubles(&dispatch::DISPATCH)
    .family_with_doubles(&forms::FORMS)
    .inputs(&[Input::Of(&[
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19,
    ])])
    .setup(|e, case| {
        map_page(e, 0x0126_e000);
        map_page(e, 0x0101_a000);
        map_page(e, 0x0107_f000);
        map_page(e, 0x0109_f000);
        e.mem.write(0x0107_f794, b".bmp\0");
        e.mem.write(0x0109_f4a4, b".tga\0");
        e.mem.write(0x0101_aa24, b".dds\0");
        e.mem.set_u32(0x0126_efc4, 1); // skip 1 mip
        e.mem.set_u32(0x0126_efc8, 1); // min 1 mip
        let mode = case.word(0);

        e.register(0x00aa_1070, |e, a| ret(e.mem.alloc(a[0].max(0x100))));
        e.register(0x00aa_10f0, |_, _| ret(0));
        e.register(0x00aa_3e40, |e, a| ret(e.mem.alloc(a[1].max(0x100))));
        e.register(0x00aa_4060, |_, _| ret(0));
        e.register(0x00aa_2a00, |_, _| ret(1));
        e.register_double(0x00aa_27d0, move |e, a| {
            e.mem
                .write(a[0] + 0x103, if mode == 4 { b".png\0" } else { b".dds\0" });
            ret(a[0])
        });
        e.register_double(0x0046_2d80, move |e, a| {
            // Write valid DDS header (0x80 bytes) with 3 levels + DXT1 fourcc
            let buf = a[1];
            e.mem.set_u32(buf + 0x1c, 3);
            e.mem.set_u32(buf + 0x50, 4);
            e.mem.set_u32(
                buf + 0x54,
                match mode {
                    18 => 0x3554_5844,
                    19 => 0,
                    _ => 0x3154_5844,
                },
            );
            ret(a[2])
        });
        e.register(0x00ff_8080, |_, _| ret(0)); // file delete
        e.register_double(0x00ff_8084, move |_, _| ret(u32::from(mode != 8))); // file good
        e.register_double(0x00ff_8088, move |_, _| {
            ret(if mode == 9 { 0 } else { 0x140 })
        }); // file size
        let file_obj = make_obj_vt(
            e,
            &[(0x0, 0x00ff_8080), (0x4, 0x00ff_8084), (0x1c, 0x00ff_8088)],
            0x20,
        );
        e.register_double(0x00aa_1a20, move |_, _| {
            ret(if mode == 17 { 0 } else { file_obj })
        });
        e.register_double(0x00ee_6e22, move |e, a| {
            if mode == 10 {
                return ret(0x8876_086c);
            }
            let info = a[2];
            e.mem.set_u32(info, 8);
            e.mem.set_u32(info + 4, 8);
            e.mem
                .set_u32(info + 0x10, if mode == 3 { 21 } else { 0x3c });
            e.mem.set_u32(
                info + 0x14,
                match mode {
                    1 => 5, // cube
                    2 => 4, // volume
                    11 => 7,
                    _ => 3, // 2D
                },
            );
            e.mem.set_u32(info + 0x18, 4); // DDS
            ret(0)
        });
        let tex_stub = make_obj_vt(e, &[(8, 0x00ff_8080)], 0x20);
        for thunk in [0x00ee_6e10u32, 0x00ee_6e16, 0x00ee_6e1c] {
            e.register_double(thunk, move |e, a| {
                if mode == 12 {
                    return ret(0x8876_086c);
                }
                e.mem.set_u32(a[3], if mode == 13 { 0 } else { tex_stub });
                ret(0)
            });
        }
        e.register_double(0x00ff_808c, move |_, _| ret(u32::from(mode != 14))); // this->vslot(0xb0) init_from_d3d
        let this = make_obj_vt(e, &[(0xb0, 0x00ff_808c)], 0x84);
        let rend = e.mem.alloc(0x300);
        e.mem
            .set_u32(rend + 0x288, if mode == 16 { 0 } else { 0x3333_4444 });
        let prefs = e.mem.alloc(0x10);
        e.mem
            .set_u32(prefs, if matches!(mode, 3 | 15) { 4 } else { 0 });
        let fname = e.mem.alloc(0x20);
        e.mem.write(fname, b"textures\\test.dds\0");
        engine_core::native_draw::read_first::clear();
        if mode == 6 {
            engine_core::native_draw::read_first::put(
                fname,
                0,
                engine_core::native_draw::read_first::Read::NoFile,
            );
        } else if mode == 7 {
            let pre = e.mem.alloc(0x140);
            e.mem.set_u32(pre + 0x1c, 3);
            e.mem.set_u32(pre + 0x50, 4);
            e.mem.set_u32(pre + 0x54, 0x3154_5844);
            engine_core::native_draw::read_first::put(
                fname,
                0,
                engine_core::native_draw::read_first::Read::Bytes {
                    buffer: pre,
                    size: 0x140,
                },
            );
        }
        let file = if matches!(mode, 8 | 9 | 15) {
            file_obj
        } else {
            0
        };
        vec![
            this,
            if file == 0 { fname } else { 0 },
            if mode == 5 { 0 } else { rend },
            prefs,
            file,
        ]
    })
    .run()
    .assert_same();

    // 00e68ef0: source_texture_create_data (cube map, direct load, pixel data, missing replacement, persistent data)
    Diff::new(entry!(
        0x00e6_8ef0,
        u::source_texture_create_data(Ptr, Ptr) -> Ptr
    ))
    .family(&render::RENDER)
    .family_with_doubles(&crt::CRT)
    .family_with_doubles(&dispatch::DISPATCH)
    .family_with_doubles(&forms::FORMS)
    .family_with_doubles(&nimain::NIMAIN)
    .family_with_doubles(&shader::SHADER)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12])])
    .setup(|e, case| {
        map_page(e, 0x0101_a000);
        map_page(e, 0x0107_f000);
        map_page(e, 0x0109_f000);
        map_page(e, 0x010e_d000);
        map_page(e, 0x011a_9000);
        map_page(e, 0x011f_4000);
        map_page(e, 0x0126_e000);
        map_page(e, 0x0126_f000);
        e.mem.write(0x0107_f794, b".bmp\0");
        e.mem.write(0x0109_f4a4, b".tga\0");
        e.mem.write(0x0101_aa24, b".dds\0");
        e.mem.set_u32(0x0126_efc0, 0);
        e.mem.set_u32(0x0126_efc4, 0);
        e.mem.set_u32(0x0126_efc8, 1);
        let mode = case.word(0);
        e.mem.set_u8(0x011f_4509, u8::from(mode == 1));
        e.mem.set_u8(0x011f_4508, 1);
        e.mem.set_u8(0x011f_4448, 1);

        e.register(0x00fd_f1c0, |_, _| ret(2));
        e.register(0x00fd_f1c4, |_, _| ret(1));
        e.register(0x00a2_9680, |_, _| ret(0));
        e.register(0x00aa_13e0, |e, a| ret(e.mem.alloc(a[0])));
        e.register(0x00aa_1070, |e, a| ret(e.mem.alloc(a[0].max(0x100))));
        e.register(0x00aa_10f0, |_, _| ret(0));
        e.register(0x00aa_3e40, |e, a| ret(e.mem.alloc(a[1].max(0x100))));
        e.register(0x00aa_4060, |_, _| ret(0));
        e.register(0x00aa_2a00, |_, _| ret(1));
        e.register(0x00aa_27d0, |e, a| {
            e.mem.write(a[0] + 0x103, b".dds\0");
            ret(a[0])
        });
        e.register(0x0046_2d80, |e, a| {
            let buf = a[1];
            e.mem.set_u32(buf + 0x1c, 1);
            e.mem.set_u32(buf + 0x50, 0);
            ret(a[2])
        });
        e.register(0x00ff_8220, |_, _| ret(0));
        e.register(0x00ff_8224, |_, _| ret(1));
        e.register(0x00ff_8228, |_, _| ret(0x100));
        let file_obj = make_obj_vt(
            e,
            &[(0x0, 0x00ff_8220), (0x4, 0x00ff_8224), (0x1c, 0x00ff_8228)],
            0x20,
        );
        e.register_double(0x00aa_1a20, move |_, _| ret(file_obj));
        e.register(0x00ee_6e22, |e, a| {
            let info = a[2];
            e.mem.set_u32(info, 8);
            e.mem.set_u32(info + 4, 8);
            e.mem.set_u32(info + 0x10, 21);
            e.mem.set_u32(info + 0x14, 3);
            e.mem.set_u32(info + 0x18, 4);
            ret(0)
        });
        e.register(0x00ff_822c, |_, _| ret(3));
        e.register(0x00ff_8230, |e, a| {
            let s = make_mock_surface(e, None);
            e.mem.set_u32(a[2], s);
            ret(0)
        });
        let d3d_tex = make_obj_vt(
            e,
            &[
                (0x08, 0x00ff_8220),
                (0x28, 0x00ff_822c),
                (0x48, 0x00ff_8230),
            ],
            0x40,
        );
        e.register_double(0x00ee_6e1c, move |e, a| {
            e.mem.set_u32(a[3], d3d_tex);
            ret(0)
        });
        e.register(0x00ff_8234, |_, _| ret(1)); // init_from_d3d vtable +0xb0
        e.mem.set_u32(0x010e_d37c + 0xb0, 0x00ff_8234);
        e.register(0x00e8_a260, |e, a| {
            e.mem.set_u32(a[0] + 8, a[1]);
            e.mem.set_u32(a[0] + 0x60, a[2]);
            ret(a[0])
        });
        e.register(0x00e8_abf0, |_, _| ret(0x7777_0000));
        let fmt_slot = e.mem.alloc(0x44);
        e.register_double(0x00e8_a300, move |_, _| {
            ret(if mode == 8 { 0 } else { fmt_slot })
        });
        e.register_double(0x00e7_bd20, move |_, _| {
            ret(if mode == 11 { 0 } else { 21 })
        });
        let repl_pd = make_pixel_data(e, &[(4, 4)], 1, 4);
        e.register_double(0x00ff_8238, move |_, _| ret(repl_pd));
        e.mem.set_u32(0x011a_9600, 0x00ff_8238);

        let conv_out = make_pixel_data(e, &[(8, 8)], 1, 4);
        e.register(0x00ff_8090, |_, _| ret(0)); // read
        e.register_double(0x00ff_8094, move |_, _| ret(conv_out)); // convert
        let conv = make_obj_vt(e, &[(0x0c, 0x00ff_8090), (0x14, 0x00ff_8094)], 0x20);
        e.mem.set_u32(0x011f_4a7c, conv);

        let d3d = make_obj_vt(e, &[(0x28, 0x00ff_8098)], 0x20);
        e.register_double(0x00ff_8098, move |_, _| {
            ret(if mode == 10 { 0x8876_086c } else { 0 })
        }); // CheckDeviceFormat OK
        e.mem.set_u32(0x0126_f0d8, d3d);

        e.register_double(0x00ff_823c, move |e, a| {
            // CreateTexture (+0x5c)
            e.mem.set_u32(a[7], d3d_tex);
            ret(0)
        });
        let device = make_obj_vt(e, &[(0x5c, 0x00ff_823c)], 0x40);
        let rend = make_obj_vt(e, &[(0xa0, 0x00ff_809c)], 0x900);
        e.register_double(0x00ff_809c, move |_, _| {
            ret(match mode {
                5 | 9 => 4,
                6 | 12 => 0,
                _ => 8,
            })
        });
        e.mem.set_u32(rend + 0x288, device);
        e.mem.set_u32(rend + 0x700, fmt_slot);
        e.mem.set_u32(rend + 0x880, 0);
        engine_core::native_draw::read_first::clear();
        e.mem.set_u32(0x011f_4748, rend);

        e.register_double(0x00ff_80a0, move |_, _| {
            ret(if mode == 0 { 0x011f_4454 } else { 0 })
        });
        e.register(0x00ff_80a4, |_, _| ret(0));
        let tex = make_obj_vt(e, &[(0x8, 0x00ff_80a0), (0xa8, 0x00ff_80a4)], 0x60);
        let fname = e.mem.alloc(0x20);
        e.mem.write(fname, b"textures\\test.dds\0");
        e.mem.set_u32(tex + 0x34, fname);
        e.mem.set_u8(tex + 0x41, u8::from(mode == 1));
        e.mem.set_u32(
            tex + 0x20,
            match mode {
                5 => 2,
                7 => 0,
                _ => 1,
            },
        );
        if mode == 5 {
            e.mem.set_u32(tex + 0x18, 3);
        }
        if matches!(mode, 2 | 5..=8) {
            let source = make_pixel_data(e, &[(if mode == 2 { 8 } else { 7 }, 8)], 1, 4);
            e.mem.set_u32(tex + 0x3c, source);
        } else if matches!(mode, 4 | 9..=12) {
            let source = make_persistent_data(e, &[(if mode == 4 { 8 } else { 7 }, 8)], 1, 4);
            e.mem.set_u32(tex + 0x38, source);
        }
        vec![tex, rend]
    })
    .run()
    .assert_same();
}

#[test]
fn unplaced_b_g5_renderer_device_resources_and_draw() {
    // 00e74c00: renderer_check_device_status (OK, NOTRESET -> reset_device, LOST first time w/ 2 callbacks ok & fail, LOST already, slot 0x200)
    let cb_calls = Rc::new(Cell::new(0usize));
    let cc = cb_calls.clone();
    Diff::new(entry!(
        0x00e7_4c00,
        u::renderer_check_device_status(Ptr) -> bool
    ))
    .family(&render::RENDER)
    .family_with_doubles(&crt::CRT)
    .family_with_doubles(&shader::SHADER)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .setup(move |e, case| {
        map_page(e, 0x0126_f000);
        let mode = case.word(0);
        e.mem.set_u8(0x0126_f0d0, u8::from(mode == 0));
        e.register(0x00e7_36b0, |_, _| ret(1));
        e.register(0x00a2_9680, |_, _| ret(0));
        e.register_double(0x00ff_8100, move |_, _| {
            ret(match mode {
                0 => 0,           // D3D_OK
                1 => 0x8876_0869, // DEVICENOTRESET
                _ => 0x8876_0868, // DEVICELOST
            })
        });
        e.register(0x00ff_8104, |_, _| ret(0));
        let rend = e.mem.alloc(0xc00);
        let alternate = e.mem.alloc(8);
        e.mem.set_u32(alternate + 4, 2);
        let cc1 = cc.clone();
        e.register_double(0x00ff_8108, move |e, a| {
            if mode == 7 {
                e.mem.set_u32(rend + 0xb08, alternate);
            }
            cc1.set(cc1.get() + 1);
            ret(u32::from(a[0] != 2))
        });
        let dev = make_obj_vt(e, &[(0xc, 0x00ff_8100), (0x200, 0x00ff_8104)], 0x40);
        e.mem.set_u32(rend + 0x288, dev);
        e.mem.set_u8(rend + 0x6fc, u8::from(mode == 4));
        let cbs = e.mem.alloc(8);
        let data = e.mem.alloc(8);
        e.mem.set_u32(cbs, if mode == 5 { 0 } else { 0x00ff_8108 });
        e.mem.set_u32(cbs + 4, 0x00ff_8108);
        e.mem.set_u32(data, 1);
        e.mem.set_u32(data + 4, if mode == 3 { 2 } else { 1 });
        e.mem.set_u32(rend + 0xaf8, cbs);
        e.mem.set_u16(rend + 0xafe, if mode == 6 { 0 } else { 2 });
        e.mem.set_u32(rend + 0xb08, data);
        vec![rend]
    })
    .run()
    .assert_same();
    assert!(cb_calls.get() >= 12);

    // 00e74cc0: renderer_prepare_geometry_buffers (null, !has_streams, vslot 0x20 true, dirty != 0, clean)
    Diff::new(entry!(
        0x00e7_4cc0,
        u::renderer_prepare_geometry_buffers(Ptr, Ptr)
    ))
    .family(&render::RENDER)
    .family_with_doubles(&shader::SHADER)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        let mode = case.word(0);
        e.register_double(0x00e8_eeb0, move |_, _| ret(u32::from(mode >= 2)));
        e.register(0x00e8_ef10, |_, _| ret(0));
        e.register(0x00e7_23a0, |_, _| ret(0));
        e.register(0x00ff_8110, |_, _| ret(0));
        e.register_double(0x00ff_8114, move |_, _| ret(u32::from(mode == 2)));
        let obj = make_obj_vt(e, &[(0x1c, 0x00ff_8110), (0x20, 0x00ff_8114)], 0x40);
        let bufs = e.mem.alloc(0x50);
        e.mem.set_u32(bufs + 8, obj);
        e.mem.set_u32(bufs + 0x38, 0x1234);
        let geom = e.mem.alloc(0x30);
        e.mem.set_u16(geom + 0x18, if mode == 3 { 0x5 } else { 0 });
        e.mem.set_u32(geom + 0x1c, bufs);
        vec![0x1111_0000, if mode == 0 { 0 } else { geom }]
    })
    .run()
    .assert_same();

    // 00e74dc0: renderer_flush_resource_queue (lost skip, 2-element queue with RTTI match, resolve + recreate add + dup skip)
    Diff::new(entry!(
        0x00e7_4dc0,
        u::renderer_flush_resource_queue(Ptr) -> bool
    ))
    .family(&render::RENDER)
    .family_with_doubles(&cell_refs::CELL_REFS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        let mode = case.word(0);
        e.register(0x00fd_f1c0, |_, _| ret(2));
        e.register(0x00fd_f1c4, |_, _| ret(1));
        e.register(0x00a5_a310, |_, _| ret(0));
        e.register(0x00ff_8120, |_, _| ret(0)); // device slot 0x88
        let derived = e.mem.alloc(8);
        e.mem.set_u32(derived + 4, 0x0126_f59c);
        e.register_double(0x00ff_8124, move |_, _| {
            ret(if mode == 3 { derived } else { 0x0126_f59c })
        }); // RTTI
        e.register_double(0x00ff_8128, move |_, _| ret(u32::from(mode != 4))); // slot 0x64 & 0x4c
        let res0 = make_obj_vt(
            e,
            &[
                (0x0c, 0x00ff_8124),
                (0x4c, 0x00ff_8128),
                (0x64, 0x00ff_8128),
            ],
            0x40,
        );
        e.mem.set_u32(res0 + 0x14, 0xaaaa);
        e.mem.set_u32(res0 + 0x18, 0xbbbb);
        let res1 = make_obj_vt(
            e,
            &[
                (0x0c, 0x00ff_8124),
                (0x4c, 0x00ff_8128),
                (0x64, 0x00ff_8128),
            ],
            0x40,
        );
        e.register_double(0x00ff_812c, move |_, _| ret(if mode == 2 { 0 } else { 2 })); // array len
        e.register_double(0x00ff_8130, move |_, a| {
            ret(if a[1] == 0 { res0 } else { res1 })
        });
        let arr = make_obj_vt(e, &[(0xa4, 0x00ff_812c), (0xc8, 0x00ff_8130)], 0x40);
        let dev = make_obj_vt(e, &[(0x88, 0x00ff_8120)], 0x40);
        let rend = e.mem.alloc(0xa00);
        e.mem.set_u32(rend + 0x288, dev);
        e.mem.set_u8(rend + 0x6fc, u8::from(mode == 1));
        e.mem.set_u32(rend + 0x888, arr);
        // Pre-populate recreate list with res0 so res0 hits found != 0 and res1 hits list_add_tail
        let node = e.mem.alloc(0x10);
        e.mem.set_u32(node, 0);
        e.mem.set_u32(node + 8, res0);
        e.mem
            .set_u32(rend + 0x900, if mode == 3 { 0 } else { node });
        vec![rend]
    })
    .run()
    .assert_same();

    // 00e75000: renderer_drain_recreate_list (lost skip + 2-node drain verifying pool lock/unlock & vslot 0x50)
    let rec_calls = Rc::new(Cell::new(0usize));
    let rc = rec_calls.clone();
    Diff::new(entry!(
        0x00e7_5000,
        u::renderer_drain_recreate_list(Ptr) -> bool
    ))
    .family(&render::RENDER)
    .family_with_doubles(&dispatch::DISPATCH)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(move |e, case| {
        map_page(e, 0x011c_5000);
        e.mem.set_u32(0x011c_5f80, 0);
        e.mem.set_u32(0x011c_5f84, u32::from(case.word(0) == 3));
        e.mem.set_u32(0x011c_5f58, 0);
        e.register(0x00fd_f1c0, |_, _| ret(2));
        e.register(0x00fd_f1c4, |_, _| ret(1));
        e.register(0x0040_fbf0, |e, a| {
            let c = e.mem.u32(a[0] + 4).wrapping_add(1);
            e.mem.set_u32(a[0], 1);
            e.mem.set_u32(a[0] + 4, c);
            ret(0)
        });
        let rc1 = rc.clone();
        e.register_double(0x00ff_8140, move |_, _| {
            rc1.set(rc1.get() + 1);
            ret(0)
        });
        let elem0 = make_obj_vt(e, &[(0x50, 0x00ff_8140)], 0x20);
        let elem1 = make_obj_vt(e, &[(0x50, 0x00ff_8140)], 0x20);
        let n0 = e.mem.alloc(0x10);
        let n1 = e.mem.alloc(0x10);
        e.mem.set_u32(n0, n1);
        e.mem.set_u32(n0 + 4, 0);
        e.mem.set_u32(n0 + 8, elem0);
        e.mem.set_u32(n1, 0);
        e.mem.set_u32(n1 + 4, n0);
        e.mem.set_u32(n1 + 8, elem1);
        let rend = e.mem.alloc(0xa00);
        e.mem.set_u8(rend + 0x6fc, u8::from(case.word(0) == 1));
        e.mem.set_u32(rend + 0x900, n0);
        e.mem.set_u32(rend + 0x904, n1);
        e.mem
            .set_u32(rend + 0x908, if case.word(0) == 2 { 0 } else { 2 });
        vec![rend]
    })
    .run()
    .assert_same();
    assert!(rec_calls.get() >= 4);

    // 00e750e0: renderer_draw_single_geometry (lost/null skip, cold lazy own-state creation, warm reuse)
    Diff::new(entry!(
        0x00e7_50e0,
        u::renderer_draw_single_geometry(Ptr, Ptr)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .family(&render::RENDER)
    .family_with_doubles(&crt::CRT)
    .family_with_doubles(&dispatch::DISPATCH)
    .family_with_doubles(&cell_refs::CELL_REFS)
    .family_with_doubles(&scene::SCENE)
    .family_with_doubles(&nimain::NIMAIN)
    .family_with_doubles(&shader::SHADER)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        map_page(e, 0x011a_9000);
        map_page(e, 0x011f_4000);
        let mode = case.word(0);
        for i in 0..9u32 {
            e.mem
                .set_f32(0x011a_9448 + 4 * i, if i % 4 == 0 { 1.0 } else { 0.0 });
        }
        e.mem.set_u32(0x011f_426c, 0);
        e.mem.set_u32(0x011f_4270, 0);
        e.mem.set_u32(0x011f_4274, 0);
        if mode == 2 {
            for i in 0..9u32 {
                e.mem
                    .set_f32(0x011a_9448 + 4 * i, 0.37125 + i as f32 * 0.1875);
            }
            e.mem.set_f32(0x011f_426c, -1.375);
            e.mem.set_f32(0x011f_4270, 2.71875);
            e.mem.set_f32(0x011f_4274, -0.8125);
        }
        e.mem.set_u32(0x011f_49ac, 0xdead_0099);

        e.register(0x00aa_3e40, |e, a| ret(e.mem.alloc(a[1])));
        e.register(0x00aa_13e0, |e, a| ret(e.mem.alloc(a[0])));
        e.register(0x00a8_9ab0, |_, a| ret(a[0]));
        for ctor in [0x00a5_f1e0u32, 0x0043_91c0, 0x00a5_f4d0] {
            e.register(ctor, |e, a| {
                e.mem.set_u16(a[0] + 0x18, 0xffff);
                ret(a[0])
            });
        }
        e.register(0x00a5_9f50, |_, _| ret(0));
        let captured = e.mem.alloc(0x34);
        e.mem.write(captured, &[0x6b; 0x34]);
        e.register_double(0x00e7_15a0, move |e, a| {
            e.mem.write(captured, &e.mem.bytes(a[4], 0x34));
            ret(0)
        });
        e.register(0x00ff_8150, |_, _| ret(0));
        e.register(0x00ff_8154, |_, _| ret(0));

        let batch = make_obj_vt(e, &[(0x10, 0x00ff_8150)], 0x20);
        let rend = e.mem.alloc(0xa00);
        e.mem.set_u32(rend + 0xc, 0x1111_2222);
        e.mem.set_u32(rend + 0x10, 0x3333_4444);
        e.mem.set_u8(rend + 0x6fc, u8::from(mode == 0));
        let state = if mode == 2 { e.mem.alloc(0x1c) } else { 0 };
        e.mem.set_u32(rend + 0x8a8, state);
        e.mem.set_u32(rend + 0x8ac, batch);
        e.mem.set_u32(rend + 0x8b0, 0x77);
        let vb_info = e.mem.alloc(0x10);
        e.mem.set_u32(vb_info + 8, 0x1234_5678);
        let vb_list = e.mem.alloc(4);
        e.mem.set_u32(vb_list, vb_info);
        let buf_owner = make_obj_vt(e, &[(0x1c, 0x00ff_8154), (0x20, 0x00ff_8154)], 0x20);
        let buffers = e.mem.alloc(0x60);
        e.mem.set_u32(buffers + 8, buf_owner);
        e.mem.set_u32(buffers + 0x20, 1); // m_uiStreamCount
        e.mem.set_u32(buffers + 0x28, vb_list); // m_ppkVBInfo
        let geom = e.mem.alloc(0x30);
        e.mem.set_u32(geom + 0x10, u32::from(mode != 4));
        e.mem.set_u32(geom + 0x14, 0x5555_6666);
        e.mem.set_u16(geom + 0x18, 0);
        e.mem.set_u32(geom + 0x1c, buffers);
        vec![rend, if mode == 3 { 0 } else { geom }]
    })
    .run()
    .assert_same();
}

#[test]
fn unplaced_b_g5_texture_transform_and_stage_arrays() {
    // 00e7df90: build_texture_transform_matrix (all 6 modes + invalid modes 0 & 7 across ALL 5 x87 control words with fractional asymmetric matrices)
    Diff::new(entry!(
        0x00e7_df90,
        u::build_texture_transform_matrix(u32, Ptr) -> bool
    ))
    .family(&render::RENDER)
    .family(&crt::CRT)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]),
        Input::Of(&[0, 1, 2, 3]),
    ])
    .setup(|e, case| {
        map_page(e, 0x0101_6000);
        map_page(e, 0x0126_f000);
        e.mem.write(0x0126_f6d0, &[0x6b; 0x40]);
        e.set_global(0x0101_6248, 0.5f32.to_bits());
        let rend = e.mem.alloc(0xb00);
        let mat = if case.word(1) == 3 {
            0x0126_f6d0
        } else {
            e.mem.alloc(0x40)
        };
        e.set_global(0x0126_f6c4, rend);
        let seed_r: [f32; 16] = if case.word(1) == 0 {
            [
                1.333_333_4,
                -0.371_25,
                0.719_125,
                0.0,
                -0.618_034,
                1.414_213_5,
                -0.271_828,
                0.0,
                0.577_350_3,
                -1.732_050_8,
                0.866_025_4,
                0.0,
                3.141_592_7,
                -2.718_281_7,
                1.618_034,
                1.0,
            ]
        } else {
            // Includes large-magnitude + fractional terms sensitive to 24-bit vs 53-bit & directed rounding
            [
                1.0,
                1.0,
                1.0,
                0.0,
                -1.333_333_4,
                16_777_216.0,
                0.6,
                0.0,
                0.6,
                0.6,
                -16_777_216.0,
                0.0,
                16_777_216.0,
                0.6,
                0.6,
                1.0,
            ]
        };
        let seed_m: [f32; 16] = [
            16_777_216.0,
            -0.773_125,
            0.414_213_57,
            0.0,
            0.6,
            0.371_25,
            -1.257_812_5,
            0.0,
            0.6,
            -0.913_085_94,
            0.531_25,
            0.0,
            -0.333_333_34,
            0.718_75,
            1.125_122_1,
            1.0,
        ];
        for i in 0..16u32 {
            e.mem
                .set_u32(rend + 0xa40 + 4 * i, seed_r[i as usize].to_bits());
            e.mem.set_u32(mat + 4 * i, seed_m[i as usize].to_bits());
        }
        if case.word(1) == 2 {
            e.mem.set_u32(mat + 0x10, 0x7f81_2345);
            e.mem.set_u32(mat + 0x30, 0xff81_4321);
            e.mem.set_u32(rend + 0xa54, 0x7f81_6543);
        }
        vec![case.word(0), mat]
    })
    .run()
    .assert_same();

    // 00e7e7c0: stage_element_deleting_destructor (flags 0, 1, 2, 3; 2 elements with empty & non-empty NiFixedString)
    let rel_calls = Rc::new(Cell::new(0usize));
    let rc = rel_calls.clone();
    Diff::new(entry!(
        0x00e7_e7c0,
        u::stage_element_deleting_destructor(Ptr, u8) -> Ptr
    ))
    .family(&render::RENDER)
    .family(&crt::CRT)
    .family_with_doubles(&nimain::NIMAIN)
    .family_with_doubles(&shader::SHADER)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(move |e, case| {
        map_page(e, 0x0109_b000);
        install_ni_allocator(e, false);
        let empty = e.mem.alloc(0x10) + 8;
        let non_empty = e.mem.alloc(0x10) + 8;
        e.mem.set_u32(non_empty - 8, 5);
        e.set_global(0x0109_b220, empty);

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
        let mode = case.word(0);
        e.register_double(0x00aa_04e0, move |e, _| {
            if mode == 4 {
                e.set_global(0x0109_b220, non_empty);
            }
            ret(1)
        });
        let rc1 = rc.clone();
        e.register_double(0x00e8_9670, move |_, _| {
            rc1.set(rc1.get() + 1);
            ret(0)
        });

        let block = e.mem.alloc(4 + 2 * 0x68);
        e.mem.set_u32(block, if mode == 5 { 0 } else { 2 });
        let first = block + 4;
        let obj0 = e.mem.alloc(0x10);
        e.mem.set_u32(obj0 + 8, non_empty);
        let obj1 = e.mem.alloc(0x10);
        e.mem.set_u32(obj1 + 8, empty);
        e.mem.set_u32(first + 0x10, 0x1111);
        e.mem.set_u32(first + 0x18, obj0);
        e.mem.set_u32(first + 0x68 + 0x10, 0x2222);
        e.mem.set_u32(first + 0x68 + 0x18, obj1);
        // Both handles have backing reference counts when the callback switches the sentinel.
        e.mem.set_u32(empty - 8, 3);
        vec![first, if mode >= 4 { 2 } else { mode }]
    })
    .run()
    .assert_same();
    // flags 2 & 3 each loop 2 elements across at least 2 engines
    assert!(rel_calls.get() >= 8);

    // 00e7e880: stage_element_array_new (count 0, 3, overflow saturation, OOM)
    Diff::new(entry!(0x00e7_e880, u::stage_element_array_new(u32) -> Ptr))
        .family(&render::RENDER)
        .family(&crt::CRT)
        .family_with_doubles(&dispatch::DISPATCH)
        .inputs(&[Input::Of(&[0, 3, 0x0400_0000]), Input::Of(&[0, 1])])
        .setup(|e, case| {
            let oom = case.word(1) != 0;
            install_ni_allocator(e, oom);
            e.register(0x0040_1050, |_, _| ret(0));
            vec![case.word(0)]
        })
        .run()
        .assert_same();

    // 00e7ec60: stage_node_list_destroy (3-node recursive chain with dealloc count)
    let deallocs = Rc::new(Cell::new(0usize));
    let dc = deallocs.clone();
    Diff::new(entry!(0x00e7_ec60, u::stage_node_list_destroy(Ptr)))
        .family(&render::RENDER)
        .family(&crt::CRT)
        .family_with_doubles(&shader::SHADER)
        .setup(move |e, _| {
            install_ni_allocator(e, false);
            e.register(0x00e8_9670, |_, _| ret(0));
            let dc1 = dc.clone();
            e.register_double(0x00aa_4060, move |_, _| {
                dc1.set(dc1.get() + 1);
                ret(0)
            });
            let elem0 = e.mem.alloc(4 + 0x68) + 4;
            let elem2 = e.mem.alloc(4 + 0x68) + 4;
            e.mem.set_u32(elem0 - 4, 1);
            e.mem.set_u32(elem2 - 4, 1);
            e.mem.set_u32(elem0 + 0x10, 0x1111);
            e.mem.set_u32(elem2 + 0x10, 0x3333);
            let n0 = e.mem.alloc(0x10);
            let n1 = e.mem.alloc(0x10);
            let n2 = e.mem.alloc(0x10);
            e.mem.set_u32(n0, elem0);
            e.mem.set_u32(n0 + 8, n1);
            e.mem.set_u32(n1, 0);
            e.mem.set_u32(n1 + 8, n2);
            e.mem.set_u32(n2, elem2);
            e.mem.set_u32(n2 + 8, 0);
            vec![n0]
        })
        .run()
        .assert_same();
    // 2 child nodes freed across at least 2 engines
    assert!(deallocs.get() >= 4);

    // 00e80390: pass_element_array_new (count=0 via MemoryManager, count=3 via 00aa1420, overflow, OOM)
    Diff::new(entry!(0x00e8_0390, u::pass_element_array_new(u32) -> u32))
        .family(&render::RENDER)
        .family(&crt::CRT)
        .family_with_doubles(&dispatch::DISPATCH)
        .inputs(&[Input::Of(&[0, 3, 0x0400_0000]), Input::Of(&[0, 1])])
        .setup(|e, case| {
            let oom = case.word(1) != 0;
            install_ni_allocator(e, oom);
            e.register_double(0x00aa_3e40, move |e, a| {
                if oom {
                    ret(0)
                } else {
                    ret(e.mem.alloc(a[1].max(4)))
                }
            });
            e.register(0x0040_1050, |_, _| ret(0));
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}
