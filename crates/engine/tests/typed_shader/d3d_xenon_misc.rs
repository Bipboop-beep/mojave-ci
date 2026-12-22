//! Differential tests for `d3d_xenon_decl` (21) and `d3d_renderer_misc` (22) —
//! 43 functions of `gamebryo-058`, including `ROUNDING_BY_THREAD` cases on both float functions.

use super::d3d_shaders_core::{make_counted, setup_base, OBJ_SLOT_BASE, OBJ_VT};
use super::ROUNDING_BY_THREAD;
use crate::configure::Configure;
use engine_core::entry;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::shader::{d3d_renderer_misc, d3d_xenon_decl, SHADER};

const ENTER_CS: u32 = 0x00fd_f05c;
const LEAVE_CS: u32 = 0x00fd_f100;
const MEM_ALLOC: u32 = 0x00aa_3e40;
const MEM_FREE: u32 = 0x00aa_4060;
const NI_ALLOC: u32 = 0x00aa_1070;
const NI_FREE: u32 = 0x00aa_10f0;
const NI_NEW: u32 = 0x00aa_13e0;
const NI_NEW_KIND2: u32 = 0x00aa_1420;
const NI_DELETE: u32 = 0x00aa_1460;
const NI_FREE_UNSIZE: u32 = 0x00aa_1490;

fn setup_misc_world(e: &mut Engine) {
    setup_base(e);
    for page in [
        0x0101_2000u32,
        0x0101_e000,
        0x011a_a000,
        0x011a_c000,
        0x011f_d000,
        0x0120_2000,
    ] {
        e.map(page, 0x1000);
    }
    e.register(ENTER_CS, |_, _| Ret::default());
    e.register(LEAVE_CS, |_, _| Ret::default());
    e.register(MEM_ALLOC, |e, a| e.mem.alloc(a[1].max(4)).into_ret());
    e.register(MEM_FREE, |_, _| Ret::default());
    e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0].max(4)).into_ret());
    e.register(NI_FREE, |_, _| Ret::default());
    e.register(NI_NEW, |e, a| e.mem.alloc(a[0].max(4)).into_ret());
    e.register(NI_NEW_KIND2, |e, a| e.mem.alloc(a[0].max(4)).into_ret());
    e.register(NI_DELETE, |_, _| Ret::default());
    e.register(NI_FREE_UNSIZE, |_, _| Ret::default());
}

#[test]
fn texture_and_persistent_src_renderer_data() {
    Diff::new(entry!(0x00a5_f800, d3d_xenon_decl::texture_destructor(Ptr)))
        .family(&SHADER)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            setup_misc_world(e);
            let a = e.mem.alloc(0x30);
            let b = e.mem.alloc(0x30);
            let d = e.mem.alloc(0x30);
            e.mem.set_u32(a + 0x2c, b);
            e.mem.set_u32(b + 0x28, a);
            e.mem.set_u32(b + 0x2c, d);
            e.mem.set_u32(d + 0x28, b);
            e.mem.set_u32(0x011f_4500, a);
            e.mem.set_u32(0x011f_4504, d);
            let target = match c.word(0) {
                0 => a,
                1 => b,
                2 => d,
                _ => {
                    let solo = e.mem.alloc(0x30);
                    e.mem.set_u32(0x011f_4500, solo);
                    e.mem.set_u32(0x011f_4504, solo);
                    solo
                }
            };
            vec![target]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a5_fc00,
        d3d_xenon_decl::texture_get_rtti() -> u32
    ))
    .family(&SHADER)
    .setup(|_, _| Vec::new())
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_0120,
        d3d_xenon_decl::texture_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00a5_c240, NI_DELETE])
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, c| {
        setup_misc_world(e);
        e.register(0x00a5_c240, |_, _| Ret::default());
        let tex = e.mem.alloc(0x30);
        e.mem.set_u32(0x011f_4500, tex);
        if c.word(0) != 0 {
            let rd = e.mem.alloc(8);
            e.mem.set_u32(rd, OBJ_VT);
            e.mem.set_u32(tex + 0x24, rd);
        }
        vec![tex, c.word(1)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_1700,
        d3d_xenon_decl::dx9_persistent_src_link_object(Ptr, Ptr)
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00a9_8110])
    .setup(|e, _| {
        e.register(0x00a9_8110, |_, _| Ret::default());
        vec![0x1000, 0x2000]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_1710,
        d3d_xenon_decl::dx9_persistent_src_register_streamables(Ptr, Ptr) -> bool
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00a9_8170])
    .inputs(&[Input::Of(&[0, 0x100, 2])])
    .setup(|e, c| {
        let ans = c.word(0);
        e.register_double(0x00a9_8170, move |_, _| ans.into_ret());
        vec![0x1000, 0x2000]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_1730,
        d3d_xenon_decl::dx9_persistent_src_save_binary(Ptr, Ptr)
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00a9_84b0])
    .setup(|e, _| {
        e.register(0x00a9_84b0, |_, _| Ret::default());
        vec![0x1000, 0x2000]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_1740,
        d3d_xenon_decl::dx9_persistent_src_get_rtti() -> Ptr
    ))
    .family(&SHADER)
    .setup(|_, _| Vec::new())
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_1750,
        d3d_xenon_decl::dx9_persistent_src_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .goes_by_address(&[0x00a9_8240])
    .family(&SHADER)
    .goes_by_address(&[NI_DELETE])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_misc_world(e);
        e.register(0x00a9_8240, |_, _| Ret::default());
        vec![e.mem.alloc(0x94), c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_1780,
        d3d_xenon_decl::dx9_persistent_src_get_streamable_rtti() -> Ptr
    ))
    .family(&SHADER)
    .setup(|_, _| Vec::new())
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_1a90,
        d3d_xenon_decl::dx9_persistent_src_get_viewer_strings(Ptr, Ptr)
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00a9_8740, 0x00a7_d330, 0x0096_ae90])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_misc_world(e);
        e.mem.set_u32(0x0126_f9f8, 0x0e30_0000);
        e.register(0x00a9_8740, |_, _| Ret::default());
        e.register(0x00a7_d330, |_, a| (a[0] + 1).into_ret());
        e.register(0x0096_ad30, |_, _| Ret::default());
        e.register(0x0096_ae90, |e, a| {
            let v = e.mem.u32(a[2]);
            e.mem.set_u32(a[0], v);
            Ret::default()
        });
        let strings = e.mem.alloc(0x10);
        e.mem.set_u16(strings + 8, 5);
        e.mem
            .set_u16(strings + 0x0a, if c.word(0) != 0 { 5 } else { 2 });
        e.mem.set_u16(strings + 0x0e, 4);
        vec![0x1000, strings]
    })
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
}

#[test]
fn xenon_shader_declaration_all() {
    Diff::new(entry!(
        0x00e7_6350,
        d3d_xenon_decl::xenon_decl_set_entry(Ptr, u32, u32, u32, u32, u32) -> bool
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[0, 3, 4, 5, 8, 12, 13, 14, 15])])
    .setup(|e, c| {
        setup_misc_world(e);
        e.register(OBJ_SLOT_BASE + 0x94, |_, _| 1u32.into_ret());
        let decl = e.mem.alloc(0x38);
        e.mem.set_u32(decl, OBJ_VT);
        vec![decl, 1, 2, c.word(0), 7, 9]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_6450,
        d3d_xenon_decl::xenon_decl_set_entry_ex(
            Ptr, u32, u32, u32, u32, u32, u32, u32, u32
        ) -> bool
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        setup_misc_world(e);
        let built = e.mem.alloc(8);
        e.mem.set_u32(built, OBJ_VT);
        let entries = e.mem.alloc(0x1c * 2);
        e.mem.set_u32(entries + 8, 5);
        e.mem.set_u32(entries + 0x0c, 6);
        e.mem.set_u32(entries + 0x14, 7);
        e.mem.set_u32(entries + 0x18, 8);
        e.mem.set_u32(entries + 0x10, 9);
        let streams = e.mem.alloc(0x10);
        e.mem.set_u32(streams + 8, entries);
        let decl = e.mem.alloc(0x38);
        e.mem.set_u32(decl + 0x1c, 2);
        e.mem.set_u32(decl + 0x20, 1);
        e.mem.set_u32(decl + 0x24, streams);
        e.mem.set_u32(decl + 0x30, built);
        match c.word(0) {
            0 => vec![decl, 0, 2, 0, 5, 6, 7, 8, 9],
            1 => vec![decl, 1, 0, 0, 5, 6, 7, 8, 9],
            2 => vec![decl, 0, 0, 0, 5, 6, 7, 8, 9],
            3 => vec![decl, 0, 0, 0, 1, 4, 7, 8, 9],
            _ => vec![decl, 0, 0, 0, 1, 0x10, 7, 8, 9],
        }
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_6500,
        d3d_xenon_decl::xenon_decl_remove_entry(Ptr, u32, u32) -> bool
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_misc_world(e);
        let built = e.mem.alloc(8);
        e.mem.set_u32(built, OBJ_VT);
        let entries = e.mem.alloc(0x1c * 2);
        let streams = e.mem.alloc(0x10);
        e.mem.set_u32(streams + 8, entries);
        let decl = e.mem.alloc(0x38);
        e.mem.set_u32(decl + 0x1c, 2);
        e.mem.set_u32(decl + 0x20, 1);
        e.mem.set_u32(decl + 0x24, streams);
        e.mem.set_u32(decl + 0x30, built);
        match c.word(0) {
            0 => vec![decl, 2, 0],
            1 => vec![decl, 0, 1],
            _ => vec![decl, 1, 0],
        }
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_6570,
        d3d_xenon_decl::xenon_decl_clear_all_entries(Ptr, u32) -> bool
    ))
    .family(&SHADER)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_misc_world(e);
        let built = e.mem.alloc(8);
        e.mem.set_u32(built, OBJ_VT);
        let entries = e.mem.alloc(0x1c * 3);
        let streams = e.mem.alloc(0x10);
        e.mem.set_u32(streams + 8, entries);
        let decl = e.mem.alloc(0x38);
        e.mem.set_u32(decl + 0x1c, 3);
        e.mem.set_u32(decl + 0x20, 1);
        e.mem.set_u32(decl + 0x24, streams);
        e.mem.set_u32(decl + 0x30, built);
        vec![decl, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_65e0,
        d3d_xenon_decl::xenon_decl_get_vertex_stride(Ptr, u32) -> u32
    ))
    .family(&SHADER)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_misc_world(e);
        let streams = e.mem.alloc(0x10);
        e.mem.set_u32(streams + 0x0c, 0x24);
        let decl = e.mem.alloc(0x38);
        e.mem.set_u32(decl, OBJ_VT);
        e.mem.set_u32(decl + 0x20, 1);
        e.mem.set_u32(decl + 0x24, streams);
        vec![decl, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_6610,
        d3d_xenon_decl::xenon_decl_set_software_vp(Ptr, u8)
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[0, 1, 0x5a])])
    .setup(|e, c| vec![e.mem.alloc(0x38), c.word(0)])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_6620,
        d3d_xenon_decl::xenon_decl_get_software_vp(Ptr) -> u8
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[0, 1, 0xa5])])
    .setup(|e, c| {
        let decl = e.mem.alloc(0x38);
        e.mem.set_u8(decl + 0x34, c.word(0).to_le_bytes()[0]);
        vec![decl]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_6630,
        d3d_xenon_decl::xenon_decl_get_d3d_declaration(Ptr, Ptr, Ptr) -> bool
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[0, 0x7700])])
    .setup(|e, c| {
        setup_misc_world(e);
        let built = c.word(0);
        e.register_double(OBJ_SLOT_BASE + 0xb4, move |_, _| built.into_ret());
        let decl = e.mem.alloc(0x38);
        e.mem.set_u32(decl, OBJ_VT);
        e.mem.set_u32(decl + 0x20, 3);
        vec![decl, e.mem.alloc(4), e.mem.alloc(4)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_6700,
        d3d_xenon_decl::xenon_shader_declaration_create(Ptr, u32, u32) -> Ptr
    ))
    .family(&SHADER)
    .goes_by_address(&[NI_NEW, NI_NEW_KIND2, 0x0040_1050, 0x00ee_88b0])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_misc_world(e);
        e.register(0x0040_1050, |_, _| Ret::default());
        e.register(0x00ee_88b0, |_, a| a[0].into_ret());
        let mode = c.word(0);
        if mode == 1 {
            e.register(NI_NEW, |_, _| 0u32.into_ret());
        }
        let dev = e.mem.alloc(8);
        e.mem.set_u32(dev, OBJ_VT);
        let renderer = e.mem.alloc(0x8c0);
        e.mem.set_u32(renderer + 0x288, dev);
        e.mem.set_u32(renderer + 0x6e8, 2);
        vec![renderer, 3, if mode == 0 { 3 } else { 2 }]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_8510,
        d3d_xenon_decl::xenon_decl_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&SHADER)
    .goes_by_address(&[NI_FREE_UNSIZE, NI_DELETE, 0x00ee_88d0])
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, c| {
        setup_misc_world(e);
        e.register(0x00ee_88d0, |_, _| Ret::default());
        let dev = e.mem.alloc(8);
        e.mem.set_u32(dev, OBJ_VT);
        let decl = e.mem.alloc(0x38);
        e.mem.set_u32(decl + 0x10, dev);
        e.mem.set_u32(decl + 0x2c, 0x5500);
        if c.word(0) != 0 {
            let built = e.mem.alloc(8);
            e.mem.set_u32(built, OBJ_VT);
            e.mem.set_u32(decl + 0x30, built);
        }
        vec![decl, c.word(1)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_8840,
        d3d_xenon_decl::d3d_declaration_construct(Ptr) -> Ptr
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00ee_88b0])
    .setup(|e, _| {
        e.register(0x00ee_88b0, |_, a| a[0].into_ret());
        let decl = e.mem.alloc(0x38);
        e.mem.write(decl, &[0xcc; 0x38]);
        vec![decl]
    })
    .run()
    .assert_same();
}

#[test]
fn renderer_misc_containers_paths_and_creators() {
    Diff::new(entry!(
        0x00a1_1db0,
        d3d_renderer_misc::pointer_list_add_node_tail(Ptr, Ptr)
    ))
    .family(&SHADER)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        let list = e.mem.alloc(0x10);
        let node = e.mem.alloc(0x0c);
        e.mem.set_u32(node, 0xdead);
        if c.word(0) != 0 {
            let first = e.mem.alloc(0x0c);
            e.mem.set_u32(list, first);
            e.mem.set_u32(list + 4, first);
            e.mem.set_u32(list + 8, 1);
        }
        vec![list, node]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_6540,
        d3d_renderer_misc::pixel_format_eq(Ptr, Ptr) -> bool
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .setup(|e, c| {
        let make = |e: &mut Engine| {
            let f = e.mem.alloc(0x50);
            e.mem.set_u8(f, 1);
            e.mem.set_u8(f + 1, 32);
            e.mem.set_u32(f + 4, 6);
            e.mem.set_u32(f + 8, 2);
            e.mem.set_u32(f + 0x0c, 0x15);
            for comp in 0..4u32 {
                let at = f + 0x14 + 0x0c * comp;
                e.mem.set_u32(at, comp);
                e.mem.set_u32(at + 4, 1);
                e.mem.set_u8(at + 8, 8);
            }
            f
        };
        let a = make(e);
        let b = make(e);
        match c.word(0) {
            0 => {}
            1 => e.mem.set_u32(b + 4, 7),
            2 => e.mem.set_u8(b, 2),
            3 => e.mem.set_u32(b + 0x0c, 0x16),
            4 => {
                e.mem.set_u32(b + 0x0c, 0xffff_ffff);
            }
            5 => {
                e.mem.set_u32(a + 0x0c, 0xffff_ffff);
                e.mem.set_u32(b + 0x0c, 0x99);
            }
            6 => e.mem.set_u8(b + 0x41, 1),
            _ => e.mem.set_u32(b + 0x10, 0x77),
        }
        vec![a, b]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_81a0,
        d3d_renderer_misc::texture_renderer_data_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00a5_d3d0, NI_DELETE])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_misc_world(e);
        e.register(0x00a5_d3d0, |_, _| Ret::default());
        vec![e.mem.alloc(0x60), c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00aa_1ad0,
        d3d_renderer_misc::file_write_swapped(u32, u32, u32, u32, u32) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(&[NI_ALLOC, NI_FREE, 0x00ec_44d0, 0x00aa_1de0, 0x00aa_1810])
    .inputs(&[Input::Of(&[0, 0x10])])
    .setup(|e, c| {
        setup_misc_world(e);
        e.register(0x00ec_44d0, |e, a| {
            let bytes = e.mem.bytes(a[1], a[2]);
            e.mem.write(a[0], &bytes);
            a[0].into_ret()
        });
        e.register(0x00aa_1de0, |_, _| Ret::default());
        e.register(0x00aa_1810, |_, _| 0x55u32.into_ret());
        let src = e.mem.alloc(0x10);
        e.mem.write(src, &[0x11; 0x10]);
        vec![0x0e20_0000, src, c.word(0), 7, 8]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00aa_1b60,
        d3d_renderer_misc::file_create_default(u32, u32, u32) -> u32
    ))
    .family(&SHADER)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_misc_world(e);
        if c.word(0) == 0 {
            e.register(MEM_ALLOC, |_, _| 0u32.into_ret());
        }
        e.register(0x00aa_14d0, |_, a| (a[0] + 4).into_ret());
        vec![1, 2, 3]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00aa_1b90,
        d3d_renderer_misc::file_set_create_handler(u32)
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[0, 0x1234])])
    .setup(|e, c| {
        setup_misc_world(e);
        vec![c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00aa_1bb0,
        d3d_renderer_misc::create_directory_recursive(u32) -> bool
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00ec_65a6, 0x00aa_2a00])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        setup_misc_world(e);
        let mode = c.word(0);
        e.register_double(0x0e50_0000, move |e, a| {
            let s = e.mem.cstr(a[0]);
            u32::from(mode == 0 || (mode == 1 && s == b"c:")).into_ret()
        });
        e.register_double(0x0e60_0000, move |_, _| u32::from(mode == 1).into_ret());
        e.mem.set_u32(0x011a_c230, 0x0e50_0000);
        e.mem.set_u32(0x011a_c22c, 0x0e60_0000);
        e.register(0x00ec_65a6, |e, a| {
            let s = e.mem.cstr(a[2]);
            e.mem.set_cstr(a[0], &s);
            let mut i = u32::try_from(s.len()).unwrap_or(0) + 1;
            while i < a[1] {
                e.mem.set_u8(a[0] + i, b'x');
                i += 1;
            }
            0u32.into_ret()
        });
        e.register(0x00aa_2a00, |_, _| 1u32.into_ret());
        let path = e.mem.alloc(0x110);
        match mode {
            0 | 1 => e.mem.set_cstr(path, b"c:\\a\\b"),
            2 => e.mem.set_cstr(path, b"/a/b"),
            _ => {
                let long = vec![b'a'; 0x105];
                e.mem.set_cstr(path, &long);
            }
        }
        vec![path]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00aa_1d50,
        d3d_renderer_misc::creator_get_shader_creation_flags(Ptr) -> u32
    ))
    .family(&SHADER)
    .setup(|e, _| {
        let this = e.mem.alloc(8);
        e.mem.set_u32(this + 4, 0x41);
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00b7_99c0,
        d3d_renderer_misc::pointer_array_remove_all(Ptr)
    ))
    .family(&SHADER)
    .setup(|e, _| {
        setup_misc_world(e);
        let o0 = make_counted(e, 1);
        let o1 = make_counted(e, 2);
        let elems = e.mem.alloc(0x0c);
        e.mem.set_u32(elems, o0);
        e.mem.set_u32(elems + 8, o1);
        let arr = e.mem.alloc(0x10);
        e.mem.set_u32(arr + 4, elems);
        e.mem.set_u16(arr + 0x0a, 3);
        e.mem.set_u16(arr + 0x0c, 2);
        vec![arr]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00b7_9a60,
        d3d_renderer_misc::new_pointer_array(u32) -> Ptr
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[0, 3, 0x3fff_ffff, 0x4000_0000])])
    .setup(|e, c| {
        setup_misc_world(e);
        let count = c.word(0);
        if count >= 0x3fff_ffff {
            e.register(MEM_ALLOC, |_, _| 0u32.into_ret());
        }
        e.register(0x00ec_782f, |_, _| Ret::default());
        vec![count]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00b7_9d70,
        d3d_renderer_misc::get_byte_10(Ptr) -> u8
    ))
    .family(&SHADER)
    .setup(|e, _| {
        let this = e.mem.alloc(0x28);
        e.mem.set_u8(this + 0x10, 0x5a);
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00b7_9d80,
        d3d_renderer_misc::set_byte_24(Ptr, u8) -> bool
    ))
    .family(&SHADER)
    .setup(|e, _| vec![e.mem.alloc(0x28), 0xc3])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e6_d760,
        d3d_renderer_misc::renderer_get_built_declaration(Ptr, u32) -> u32
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[0, 3])])
    .setup(|e, c| {
        setup_misc_world(e);
        e.register(OBJ_SLOT_BASE + 0xb4, |_, a| (a[0] + 1).into_ret());
        let obj = e.mem.alloc(8);
        e.mem.set_u32(obj, OBJ_VT);
        e.mem.set_u32(0x0126_f108 + 12, obj);
        vec![0x1000, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e6_dfc0,
        d3d_renderer_misc::renderer_init_sampler_formats(Ptr, Ptr, u32, u32)
    ))
    .family(&SHADER)
    .setup(|e, _| {
        setup_misc_world(e);
        for off in [
            0x888u32, 0x8d0, 0xb58, 0x960, 0x9f0, 0xac8, 0x498, 0x4e0, 0x528, 0x408, 0xd08, 0x450,
            0x720, 0x768, 0x6d8, 0x648, 0x5b8, 0x600, 0x690, 0x570,
        ] {
            e.mem
                .set_u32(0x011a_a000 + off + 0xc, 0x1100 + (off & 0xff));
        }
        e.register(OBJ_SLOT_BASE + 0x28, |_, a| {
            u32::from(a[6] == 0x1160).into_ret()
        });
        let d3d = e.mem.alloc(8);
        e.mem.set_u32(d3d, OBJ_VT);
        e.mem.set_u32(0x0126_f0d8, d3d);
        let renderer = e.mem.alloc(0x600);
        e.mem.set_u32(renderer + 0x5c4, 0);
        e.mem.set_u32(renderer + 0x5c8, 1);
        e.mem.set_u32(renderer + 0x5d0, 0x16);
        let block = e.mem.alloc(0x58);
        e.mem.set_u32(block, 0x7777);
        vec![renderer, block, 1, 3]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e6_e630,
        d3d_renderer_misc::pointer_map_get_next_ref(Ptr, Ptr, Ptr, Ptr)
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_misc_world(e);
        e.register(OBJ_SLOT_BASE + 4, |_, a| {
            a.get(1).map_or(0, |k| k & 3).into_ret()
        });
        let v0 = make_counted(e, 1);
        let v1 = make_counted(e, 1);
        let i0 = e.mem.alloc(0x0c);
        let i1 = e.mem.alloc(0x0c);
        let i2 = e.mem.alloc(0x0c);
        e.mem.set_u32(i0, i1);
        e.mem.set_u32(i0 + 4, 4);
        e.mem.set_u32(i0 + 8, v0);
        e.mem.set_u32(i1 + 4, 8);
        e.mem.set_u32(i1 + 8, v1);
        e.mem.set_u32(i2 + 4, 3);
        let buckets = e.mem.alloc(0x10);
        e.mem.set_u32(buckets, i0);
        e.mem.set_u32(buckets + 0x0c, i2);
        let map = e.mem.alloc(0x10);
        e.mem.set_u32(map, OBJ_VT);
        e.mem.set_u32(map + 4, 4);
        e.mem.set_u32(map + 8, buckets);
        let iter = e.mem.alloc(4);
        let key = e.mem.alloc(4);
        let val = e.mem.alloc(4);
        match c.word(0) {
            0 => e.mem.set_u32(iter, i0),
            1 => {
                e.mem.set_u32(iter, i1);
                e.mem.set_u32(val, v0);
            }
            _ => {
                e.mem.set_u32(iter, i2);
                e.mem.set_u32(val, v1);
            }
        }
        vec![map, iter, key, val]
    })
    .run()
    .assert_same();

    let configure = |diff: Diff, offsets: [u32; 2]| {
        diff.family(&SHADER).setup(move |e, _| {
            let this = e.mem.alloc(0xb20);
            for (idx, off) in offsets.iter().enumerate() {
                let block = e.mem.alloc(0x10);
                for s in 0..4u32 {
                    e.mem.set_u32(block + 4 * s, 0x0e00_0000 + s);
                }
                e.mem.set_u32(this + *off + 4, block);
                e.mem.set_u16(this + *off + 8, 4);
                e.mem
                    .set_u16(this + *off + 0x0a, if idx == 0 { 3 } else { 0 });
                e.mem
                    .set_u16(this + *off + 0x0c, if idx == 0 { 3 } else { 0 });
            }
            vec![this]
        })
    };
    Diff::new(entry!(
        0x00e6_e730,
        d3d_renderer_misc::renderer_clear_arrays_first_pair(Ptr)
    ))
    .with(|d| configure(d, [0xad4u32, 0xae4]))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e6_e7b0,
        d3d_renderer_misc::renderer_clear_arrays_second_pair(Ptr)
    ))
    .with(|d| configure(d, [0xaf4u32, 0xb04]))
    .run()
    .assert_same();

    let configure = |diff: Diff| {
        diff.family(&SHADER)
            .goes_by_address(&[NI_DELETE, NI_FREE])
            .inputs(&[Input::Flag])
            .setup(|e, c| {
                setup_misc_world(e);
                let this = e.mem.alloc(0x10);
                e.mem.set_u32(this + 8, 0x6000);
                vec![this, c.word(0)]
            })
    };
    Diff::new(entry!(
        0x00e9_1be0,
        d3d_renderer_misc::creator_base_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .with(configure)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e9_1c10,
        d3d_renderer_misc::creator_hlsl_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .with(configure)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e9_1c40,
        d3d_renderer_misc::creator_obj_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .with(configure)
    .run()
    .assert_same();
}

#[test]
fn renderer_misc_float_functions_under_thread_rounding() {
    Diff::new(entry!(
        0x00b7_9b00,
        d3d_renderer_misc::bs_shader_derived_construct(Ptr, Ptr, Ptr, Ptr, Ptr) -> Ptr
    ))
    .goes_by_address(&[0x00a8_f440, 0x00ec_782f])
    .family(&SHADER)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[
        0x4080_0000, // 4.0
        0x4040_0000, // 3.0 (non-terminating reciprocal)
        0x3f80_0001, // 1 + 2^-23
        0x0000_0000, // +0.0 -> +inf
    ])])
    .setup(|e, c| {
        setup_misc_world(e);
        e.register(0x00a8_f440, |e, a| {
            let empty = e.mem.u32(0x0109_b220);
            e.mem.set_u32(a[0] + 8, empty);
            a[0].into_ret()
        });
        e.register(0x00a5_b690, |e, _| {
            super::d3d_shaders_core::make_fixed_string(e, 1, 8).into_ret()
        });
        e.register(0x00ec_782f, |_, _| Ret::default());
        e.mem.set_u32(0x0120_23e0, c.word(0));
        let this = e.mem.alloc(0x90);
        let old = make_counted(e, 1);
        e.mem.set_u32(this + 0x28, old);
        let a = make_counted(e, 0);
        let b = make_counted(e, 0);
        let d = make_counted(e, 0);
        vec![this, a, b, d, 0]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e6_d3a0,
        d3d_renderer_misc::build_strip_particle_vertices(Ptr, u32, u32, u32, u32, u32)
    ))
    .family(&SHADER)
    .goes_by_address(&[
        0x00c2_5db0,
        0x00c2_5dd0,
        0x00c2_5e70,
        0x00c2_5e90,
        0x00c2_5eb0,
        0x00c2_6350,
    ])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Flag, Input::Of(&[0, 1])])
    .setup(|e, c| {
        setup_misc_world(e);
        e.mem.set_u64(0x0101_e568, 255.0f64.to_bits());
        e.mem.set_u32(0x0101_2054, (-1.0f32).to_bits());
        let with_bytes = c.word(0) != 0;
        let step = if c.word(1) == 0 {
            0.333_333_34f32
        } else {
            0.142_857_15f32
        };
        let strips = e.mem.alloc(0x80);
        e.mem.set_u16(strips + 0x50, 3);
        if with_bytes {
            let bytes = e.mem.alloc(4);
            e.mem.write(bytes, &[10, 20, 30]);
            e.mem.set_u32(strips + 0x64, bytes);
        }
        let records = e.mem.alloc(0x60);
        for (i, (first, modulus)) in [(1u16, 3u32), (0, 3), (0, 2)].iter().enumerate() {
            let rec = records + 0x20 * u32::try_from(i).unwrap_or(0);
            e.mem.set_u32(rec + 0x10, *modulus);
            e.mem.set_u16(rec + 0x14, *first);
        }
        e.mem.set_u32(strips + 0x7c, records);
        let color = e.mem.alloc(0x10);
        for (i, val) in [0.73f32, 0.501_960_8, 0.123_456_79, 0.25]
            .iter()
            .enumerate()
        {
            e.mem
                .set_f32(color + 4 * u32::try_from(i).unwrap_or(0), *val);
        }
        e.register(0x00c2_5db0, |_, a| {
            [2u32, 1, 2][usize::try_from(a[1]).unwrap_or(0)].into_ret()
        });
        e.register(0x00c2_5dd0, |_, _| Ret::default());
        e.register_double(0x00c2_5eb0, move |_, _| step.into_ret());
        e.map(0x1000, 0x2000);
        e.register(0x00c2_5e70, |_, a| (0x1000 + 0x100 * a[2]).into_ret());
        e.register(0x00c2_5e90, |_, a| (0x2000 + 0x100 * a[2]).into_ret());
        e.register_double(0x00c2_6350, move |_, _| color.into_ret());

        let indices = e.mem.alloc(0x40);
        let counts = e.mem.alloc(8);
        vec![
            e.mem.alloc(0x400),
            e.mem.alloc(0x400),
            indices,
            strips,
            counts,
            counts + 4,
        ]
    })
    .run()
    .assert_same();
}
