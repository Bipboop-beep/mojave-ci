//! Differential tests for `NiDX9TextureData`, `NiDX9SourceCubeMapData`, pixel format matching
//! (`d3d_texture_data`, 15), and `NiDX9LightManager` / `LightEntry` (`d3d_light_manager`, 16)
//! (`gamebryo-062`, 31 functions).

use super::d3d_shaders_core::{setup_base, OBJ_SLOT_BASE, OBJ_VT};
use super::ROUNDING_BY_THREAD;
use crate::configure::Configure;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::{entry, Engine};
use engine_typed::shader::{d3d_light_manager as lm, d3d_texture_data as td, SHADER};

const LOCK_ACQUIRE: u32 = 0x0040_fbf0;
const ALLOCATE_NODE: u32 = 0x0043_a010;
const LIST_REMOVE_ALL: u32 = 0x004e_d900;
const LIST_REMOVE_TAIL: u32 = 0x004e_df00;
const LIST_REMOVE_ITEM: u32 = 0x0057_c730;
const LIST_REMOVE_HEAD: u32 = 0x007b_5390;
const REPORT_EMPTY: u32 = 0x00a2_9680;
const MAP_GET_AT: u32 = 0x00a5_3c30;
const NI_OBJECT_CONSTRUCT: u32 = 0x00a5_d3a0;
const NI_OBJECT_DESTRUCT: u32 = 0x00a5_d3d0;
const REPLACEMENT_DATA: u32 = 0x00a6_2a10;
const GET_IMAGE_CONVERTER: u32 = 0x00a7_6640;
const PIXEL_FORMAT_DEFAULT: u32 = 0x00a7_cca0;
const NI_ALLOC: u32 = 0x00aa_1070;
const NI_FREE: u32 = 0x00aa_10f0;
const NI_NEW: u32 = 0x00aa_13e0;
const NI_DELETE: u32 = 0x00aa_1460;
const MEM_FREE: u32 = 0x00aa_4060;
const MAP_SET_AT: u32 = 0x00b5_7ea0;
const MAP_REMOVE_ALL: u32 = 0x00b6_01a0;
const COPY_SURFACE: u32 = 0x00e6_8150;
const COPY_SOURCE_SURFACE: u32 = 0x00e6_83d0;
const CUBE_SET_MIPMAP: u32 = 0x00e6_8760;
const CUBE_BASE_CONSTRUCT: u32 = 0x00e6_87a0;
const CUBE_BASE_DESTRUCT: u32 = 0x00e6_8830;
const MAP_REMOVE_AT: u32 = 0x00e9_1fd0;
const MEMSET: u32 = 0x00ec_61c0;
const MAP_FIRST_POS: u32 = 0x00ee_8ac0;

fn setup_tex_light(e: &mut Engine) {
    setup_base(e);
    e.map(0x0101_3000, 0x1000);
    e.map(0x0101_e000, 0x2000);
    e.map(0x0106_6000, 0x1000);
    e.map(0x010e_f000, 0x1000);
    e.mem.set_u32(0x010e_fc34, OBJ_SLOT_BASE);
    e.map(0x011f_4000, 0x1000);
    e.map(0x011c_5000, 0x1000);
    e.map(0x0126_f000, 0x1000);
    e.set_global(0x0101_3ea4, 0.01f32);
    e.set_global(0x0101_e568, 255.0f64);
    e.set_global(0x0101_ff40, 3.141_592_741_012_573_2f64);
    e.set_global(0x0106_6808, 90.0f64);
    e.set_global(0x0126_f9c4, 1000.0f32);
    for addr in [
        LOCK_ACQUIRE,
        LIST_REMOVE_ALL,
        LIST_REMOVE_TAIL,
        LIST_REMOVE_ITEM,
        LIST_REMOVE_HEAD,
        REPORT_EMPTY,
        NI_OBJECT_DESTRUCT,
        PIXEL_FORMAT_DEFAULT,
        NI_FREE,
        NI_DELETE,
        MEM_FREE,
        MAP_SET_AT,
        MAP_REMOVE_ALL,
        COPY_SURFACE,
        COPY_SOURCE_SURFACE,
        CUBE_SET_MIPMAP,
        CUBE_BASE_DESTRUCT,
        MAP_REMOVE_AT,
    ] {
        e.register(addr, |_, _| Ret::default());
    }
    e.register(NI_OBJECT_CONSTRUCT, |_, a| a[0].into_ret());
    e.register(ALLOCATE_NODE, |e, _| e.mem.alloc(0x10).into_ret());
    e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0].max(4)).into_ret());
    e.register(NI_NEW, |e, a| e.mem.alloc(a[0].max(4)).into_ret());
    e.register(MEMSET, |e, a| {
        for i in 0..a[2] {
            e.mem.set_u8(a[0] + i, a[1].to_le_bytes()[0]);
        }
        a[0].into_ret()
    });
    e.register(CUBE_BASE_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0] + 8, a[1]);
        e.mem.set_u32(a[0] + 0x60, a[2]);
        a[0].into_ret()
    });
}

#[test]
fn texture_data_format_matching_and_lifecycle() {
    Diff::new(entry!(0x00e8_9ed0, td::pick_pixel_format(Ptr, Ptr) -> u32))
        .family(&SHADER)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]),
            Input::Of(&[0, 1, 2, 3, 0xffff_ffff]),
            Input::Flag,
        ])
        .setup(|e, c| {
            let req = e.mem.alloc(8);
            e.mem.set_u32(req, c.word(0));
            e.mem.set_u32(req + 4, c.word(1));
            let tbl = e.mem.alloc(0x58);
            if c.word(2) != 0 {
                for off in (0..0x58u32).step_by(4) {
                    e.mem.set_u32(tbl + off, 0x100 + off);
                }
            } else {
                e.mem.set_u32(tbl + 0x14, 0x114);
                e.mem.set_u32(tbl + 0x30, 0x130);
                e.mem.set_u32(tbl + 0x54, 0x154);
            }
            vec![req, tbl]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00e8_a120,
        td::texture_data_read_d3d_desc(Ptr, u32) -> bool
    ))
    .family(&SHADER)
    .goes_by_address(&[PIXEL_FORMAT_DEFAULT])
    .inputs(&[Input::Of(&[2, 3, 4, 5]), Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_tex_light(e);
        let kind = c.word(0);
        let mode = c.word(1);
        let tex = e.mem.alloc(8);
        e.mem.set_u32(tex, OBJ_VT);
        e.register(OBJ_SLOT_BASE + 0x34, |_, _| 5u32.into_ret());
        e.register_double(OBJ_SLOT_BASE + 0x28, move |_, _| kind.into_ret());
        e.register_double(OBJ_SLOT_BASE + 0x44, move |e, a| {
            if mode == 0 {
                return 0x8000_4005u32.into_ret();
            }
            let fmt = if mode == 1 { 0x28 } else { 0x15 };
            e.mem.set_u32(a[2], fmt);
            e.mem.set_u32(a[2] + 0x10, 32);
            e.mem.set_u32(a[2] + 0x14, 16);
            e.mem.set_u32(a[2] + 0x18, 64);
            e.mem.set_u32(a[2] + 0x1c, 128);
            0u32.into_ret()
        });
        vec![e.mem.alloc(0x6c), tex]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_a1f0,
        td::pixel_format_get_channel(Ptr, u32, Ptr, Ptr, Ptr, Ptr) -> bool
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let pf = e.mem.alloc(0x44);
        e.mem.set_u32(pf + 0x14, 0x13);
        e.mem.set_u32(pf + 0x20, 7);
        e.mem.set_u32(pf + 0x24, 2);
        e.mem.set_u8(pf + 0x28, 0x10);
        e.mem.set_u8(pf + 0x29, 1);
        let out = e.mem.alloc(0x10);
        vec![pf, c.word(0), out, out + 4, out + 8, out + 12]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_a240,
        td::pixel_format_channel_count(Ptr) -> u32
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let pf = e.mem.alloc(0x44);
        for i in 0..4u32 {
            e.mem
                .set_u32(pf + 0x14 + i * 0xc, if i == c.word(0) { 0x13 } else { i });
        }
        vec![pf]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_a260,
        td::texture_data_construct(Ptr, u32, u32) -> Ptr
    ))
    .family(&SHADER)
    .goes_by_address(&[NI_OBJECT_CONSTRUCT, PIXEL_FORMAT_DEFAULT])
    .setup(|e, _| {
        setup_tex_light(e);
        let this = e.mem.alloc(0x6c);
        e.mem.write(this, &[0xaa; 0x6c]);
        vec![this, 0x1111, 0x2222]
    })
    .run()
    .assert_same();

    let configure = |has_flags: bool| {
        move |diff: Diff| {
            diff.family(&SHADER)
                .goes_by_address(&[NI_OBJECT_DESTRUCT, NI_DELETE])
                .inputs(&[Input::Flag, Input::Flag])
                .setup(move |e, c| {
                    setup_tex_light(e);
                    let holder = e.mem.alloc(8);
                    e.mem.set_u32(holder, OBJ_VT);
                    let renderer = e.mem.alloc(0x900);
                    e.mem.set_u32(renderer + 0x8b8, holder);
                    let d3d_tex = e.mem.alloc(8);
                    e.mem.set_u32(d3d_tex, OBJ_VT);
                    let this = e.mem.alloc(0x6c);
                    e.mem.set_u32(this + 0x60, renderer);
                    if c.word(0) != 0 {
                        e.mem.set_u32(this + 0x64, d3d_tex);
                    }
                    if has_flags {
                        vec![this, c.word(1)]
                    } else {
                        vec![this]
                    }
                })
        }
    };
    Diff::new(entry!(0x00e8_a2b0, td::texture_data_destruct(Ptr)))
        .with(configure(false))
        .run()
        .assert_same();
    Diff::new(entry!(0x00e8_a9e0, td::texture_data_deleting_destructor(Ptr, u32) -> Ptr))
        .with(configure(true))
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00e8_a300,
        td::find_closest_pixel_format(Ptr, Ptr, Ptr, Ptr) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(&[GET_IMAGE_CONVERTER])
    .inputs(&[
        Input::Of(&[0, 1, 4, 7, 8, 9, 11, 12, 15]),
        Input::Of(&[1, 2, 3, 4]),
        Input::Of(&[0, 1, 2, 3]),
    ])
    .setup(|e, c| {
        setup_tex_light(e);
        let conv = e.mem.alloc(8);
        e.mem.set_u32(conv, OBJ_VT);
        e.register_double(GET_IMAGE_CONVERTER, move |_, _| conv.into_ret());
        let mode = c.word(2);
        e.register_double(OBJ_SLOT_BASE + 0x10, move |_, a| {
            let ok = match mode {
                0 => a[2] == 0x2c || a[2] == 0x14 || a[2] == 0x40 || a[2] == 0x38,
                1 => a[2] == 0x4c || a[2] == 0x20 || a[2] == 0x0c || a[2] == 0x30,
                2 => a[2] == 0x10 || a[2] == 0x54 || a[2] == 0x3c,
                _ => false,
            };
            u32::from(ok).into_ret()
        });
        let pf = e.mem.alloc(0x50);
        e.mem.set_u32(pf + 4, c.word(0));
        if mode == 3 && c.word(0) == 0 {
            e.mem.set_u32(pf + 8, 1);
        }
        e.mem.set_u32(pf + 0x14, if mode == 2 { 0x13 } else { 1 });
        e.mem.set_u32(pf + 0x18, if mode == 1 { 2 } else { 1 });
        e.mem.set_u8(pf + 0x1c, if mode == 1 { 0x20 } else { 0x10 });
        e.mem.set_u32(pf + 0x20, 0x13);
        let prefs = e.mem.alloc(8);
        e.mem.set_u32(prefs, c.word(1));
        e.mem.set_u32(prefs + 4, mode & 2);
        let tbl = e.mem.alloc(0x58);
        for off in (0..0x58u32).step_by(4) {
            e.mem.set_u32(tbl + off, off);
        }
        vec![0, pf, prefs, tbl]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00e8_a9b0, td::clean_up_all_texture_data(u32)))
        .family(&SHADER)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            setup_tex_light(e);
            if c.word(0) != 0 {
                let d = e.mem.alloc(8);
                e.mem.set_u32(d, OBJ_VT);
                let t1 = e.mem.alloc(0x30);
                let t2 = e.mem.alloc(0x30);
                e.mem.set_u32(t1 + 0x2c, t2);
                e.mem.set_u32(t2 + 0x24, d);
                e.mem.set_u32(0x011f_4500, t1);
            }
            vec![0]
        })
        .run()
        .assert_same();
}

#[test]
fn cube_map_data_all_six() {
    Diff::new(entry!(
        0x00e8_aa40,
        td::cube_map_data_deleting_destructor(Ptr, u8) -> Ptr
    ))
    .family(&SHADER)
    .goes_by_address(&[CUBE_BASE_DESTRUCT, NI_DELETE])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        setup_tex_light(e);
        vec![e.mem.alloc(0x88), c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_aa70,
        td::cube_map_data_create_d3d_texture(Ptr) -> bool
    ))
    .family(&SHADER)
    .goes_by_address(&[REPORT_EMPTY])
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, c| {
        setup_tex_light(e);
        e.mem.set_u8(0x0126_f0d0, u8::from(c.word(0) != 0));
        let dev = e.mem.alloc(8);
        e.mem.set_u32(dev, OBJ_VT);
        let fail = c.word(1) != 0;
        e.register_double(OBJ_SLOT_BASE + 0x64, move |e, a| {
            if !fail {
                e.mem.set_u32(a[6], 0x5150);
                0u32.into_ret()
            } else {
                0x8876_0868u32.into_ret()
            }
        });
        let renderer = e.mem.alloc(0x300);
        e.mem.set_u32(renderer + 0x288, dev);
        let this = e.mem.alloc(0x88);
        e.mem.set_u32(this + 0x60, renderer);
        e.mem.set_u32(this + 0xc, 64);
        e.mem.set_u32(this + 0x20, 0x15);
        e.mem.set_u32(this + 0x68, 4);
        vec![this]
    })
    .run()
    .assert_same();

    let configure = |diff: Diff| {
        diff.family(&SHADER)
            .goes_by_address(&[REPORT_EMPTY])
            .inputs(&[Input::Of(&[0, 2, 3])])
            .setup(|e, c| {
                setup_tex_light(e);
                let tex = e.mem.alloc(8);
                e.mem.set_u32(tex, OBJ_VT);
                let surf = e.mem.alloc(8);
                e.mem.set_u32(surf, OBJ_VT);
                e.register_double(OBJ_SLOT_BASE + 0x48, move |e, a| {
                    if a[2] == 2 {
                        return 0x8000_4005u32.into_ret();
                    }
                    e.mem.set_u32(a[3], surf);
                    0u32.into_ret()
                });
                let this = e.mem.alloc(0x88);
                e.mem.set_u32(this + 0x64, tex);
                e.mem.set_u32(this + 0x68, c.word(0));
                vec![this, 0x3000, 2]
            })
    };
    Diff::new(entry!(
        0x00e8_aaf0,
        td::cube_map_data_copy_face_from_pixel_data(Ptr, u32, u32)
    ))
    .with(configure)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e8_ab70,
        td::cube_map_data_copy_face_from_source(Ptr, u32, u32)
    ))
    .with(configure)
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_abf0,
        td::cube_map_data_create(Ptr, Ptr) -> Ptr
    ))
    .family(&SHADER)
    .goes_by_address(&[
        REPORT_EMPTY,
        NI_NEW,
        CUBE_BASE_CONSTRUCT,
        GET_IMAGE_CONVERTER,
        REPLACEMENT_DATA,
        CUBE_SET_MIPMAP,
    ])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, c| {
        setup_tex_light(e);
        let mode = c.word(0);
        let d3d = e.mem.alloc(8);
        e.mem.set_u32(d3d, OBJ_VT);
        e.mem.set_u32(0x0126_f0d8, d3d);
        let dev = e.mem.alloc(8);
        e.mem.set_u32(dev, OBJ_VT);
        let created = e.mem.alloc(8);
        e.mem.set_u32(created, OBJ_VT);
        let surf = e.mem.alloc(8);
        e.mem.set_u32(surf, OBJ_VT);
        e.register_double(OBJ_SLOT_BASE + 0x48, move |e, a| {
            e.mem.set_u32(a[3], surf);
            0u32.into_ret()
        });
        e.register_double(OBJ_SLOT_BASE + 0x64, move |e, a| {
            if mode == 5 {
                return 0x8000_4005u32.into_ret();
            }
            e.mem.set_u32(a[6], created);
            0u32.into_ret()
        });
        e.register(OBJ_SLOT_BASE + 0x28, |_, _| 0u32.into_ret());
        let renderer = e.mem.alloc(0x900);
        e.mem.set_u32(renderer + 0x288, dev);
        e.mem.set_u8(renderer + 0x6f4, 1);
        e.mem.set_u32(0x011f_4748, renderer);
        let fmt = e.mem.alloc(0x44);
        e.mem.set_u32(fmt + 0xc, 0x15);
        if mode != 0 {
            e.mem.set_u32(renderer + 0x7b0 + 0x14, fmt);
            e.mem.set_u32(renderer + 0x7b0, fmt);
        }
        let dim = e.mem.alloc(4);
        e.mem.set_u32(dim, if mode == 3 { 3 } else { 16 });
        let sizes = e.mem.alloc(0x10);
        e.mem.set_u32(sizes + 4, 256);
        let pdata = e.mem.alloc(0x74);
        e.mem.set_u32(pdata, OBJ_VT);
        e.mem.set_u32(pdata + 4, 1);
        e.mem.set_u32(pdata + 8 + 0xc, 0x15);
        e.mem.set_u32(pdata + 0x54, dim);
        e.mem.set_u32(pdata + 0x58, dim);
        e.mem.set_u32(pdata + 0x5c, sizes);
        e.mem.set_u32(pdata + 0x60, 1);
        e.mem.set_u32(pdata + 0x6c, 6);
        let conv = e.mem.alloc(8);
        e.mem.set_u32(conv, OBJ_VT);
        e.register_double(GET_IMAGE_CONVERTER, move |_, _| conv.into_ret());
        e.register(OBJ_SLOT_BASE + 0x10, |_, _| 1u32.into_ret());
        e.register_double(OBJ_SLOT_BASE + 0x0c, move |_, _| {
            (if mode == 2 { 0 } else { pdata }).into_ret()
        });
        e.register_double(OBJ_SLOT_BASE + 0x14, move |_, _| pdata.into_ret());
        e.register_double(REPLACEMENT_DATA, move |_, _| pdata.into_ret());
        let texture = e.mem.alloc(0x48);
        e.mem.set_u32(texture + 0x20, 1);
        if mode == 1 {
            let cube = e.mem.alloc(0x98);
            e.mem.set_u32(cube + 0x14 + 0xc, 0x15);
            e.mem.set_u32(cube + 0x64, dim);
            e.mem.set_u32(cube + 0x68, dim);
            e.mem.set_u32(cube + 0x6c, sizes);
            e.mem.set_u32(cube + 0x74, 1);
            e.mem.set_u32(cube + 0x7c, 6);
            e.mem.set_u32(texture + 0x38, cube);
        } else if mode == 2 {
            e.mem.set_u32(texture + 0x34, 0x1234);
        } else if mode >= 3 {
            e.mem.set_u32(texture + 0x3c, pdata);
        }
        vec![texture, renderer]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00e8_b0c0, td::cube_map_data_refresh(Ptr)))
        .family(&SHADER)
        .goes_by_address(&[CUBE_SET_MIPMAP, GET_IMAGE_CONVERTER, REPORT_EMPTY])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            setup_tex_light(e);
            let mode = c.word(0);
            let tex_obj = e.mem.alloc(8);
            e.mem.set_u32(tex_obj, OBJ_VT);
            let surf = e.mem.alloc(8);
            e.mem.set_u32(surf, OBJ_VT);
            e.register_double(OBJ_SLOT_BASE + 0x48, move |e, a| {
                e.mem.set_u32(a[3], surf);
                0u32.into_ret()
            });
            let pdata = e.mem.alloc(0x74);
            e.mem.set_u32(pdata, OBJ_VT);
            e.mem.set_u32(pdata + 4, 1);
            e.mem.set_u32(pdata + 0x68, 7);
            e.mem.set_u32(pdata + 0x6c, 2);
            let conv = e.mem.alloc(8);
            e.mem.set_u32(conv, OBJ_VT);
            e.register_double(GET_IMAGE_CONVERTER, move |_, _| conv.into_ret());
            e.register_double(OBJ_SLOT_BASE + 0x14, move |_, _| pdata.into_ret());
            let texture = e.mem.alloc(0x44);
            if mode >= 2 {
                e.mem.set_u32(texture + 0x3c, pdata);
            }
            let this = e.mem.alloc(0x88);
            e.mem.set_u32(this + 8, texture);
            e.mem.set_u32(this + 0x64, tex_obj);
            e.mem.set_u32(this + 0x68, 1);
            e.mem.set_u8(this + 0x6c, u8::from(mode == 0));
            e.mem.set_u32(this + 0x84, if mode == 2 { 7 } else { 1 });
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn light_manager_all_sixteen() {
    Diff::new(entry!(0x00e8_b170, lm::light_manager_reset(Ptr)))
        .family(&SHADER)
        .setup(|e, _| {
            setup_tex_light(e);
            let rs = e.mem.alloc(8);
            e.mem.set_u32(rs, OBJ_VT);
            let this = e.mem.alloc(0x40);
            e.mem.set_u32(this + 0x20, rs);
            e.mem.set_u32(this + 0x24, 0x99);
            vec![this]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00e8_b1f0,
        lm::light_manager_alloc_index(Ptr) -> u32
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let this = e.mem.alloc(0x23c);
        match c.word(0) {
            0 => {}
            1 => {
                e.mem.set_u32(this + 0x38, 0xfff);
                e.mem.set_u32(this + 0x3c + 0x1fc, 0x8000_0000);
            }
            _ => {
                e.mem.write(this + 0x3c, &[0xff; 0x200]);
            }
        }
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_b250,
        lm::light_entry_update(Ptr, u32) -> bool
    ))
    .family(&SHADER)
    .goes_by_address(&[MEMSET])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::F32, Input::F32])
    .float_sweep(12)
    .setup(|e, c| {
        setup_tex_light(e);
        let entry = e.mem.alloc(0x74);
        let light = e.mem.alloc(0x120);
        let kind = c.word(0);
        e.mem.set_u32(entry + 0x68, if kind == 0 { 5 } else { 1 });
        e.mem.set_u32(light + 0xa8, 5);
        e.mem.set_u8(light + 0x9d, kind.to_le_bytes()[0]);
        e.mem.set_u32(light + 0xc4, c.f32(1).to_bits());
        for off in (0x8cu32..0x98)
            .step_by(4)
            .chain((0xc8..0xec).step_by(4))
            .chain((0xf0..0x114).step_by(4))
        {
            e.mem.set_u32(light + off, c.f32(2).to_bits() ^ (off << 12));
        }
        vec![entry, light]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_b490,
        lm::map_item_set_pair(Ptr, Ptr, u32, u32)
    ))
    .family(&SHADER)
    .setup(|e, _| vec![0, e.mem.alloc(0xc), 0x1111, 0x2222])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_b4b0,
        lm::light_entry_construct(Ptr, u32, u32) -> Ptr
    ))
    .family(&SHADER)
    .goes_by_address(&[MEMSET])
    .setup(|e, _| {
        setup_tex_light(e);
        let entry = e.mem.alloc(0x74);
        let light = e.mem.alloc(0x120);
        e.mem.set_u32(light + 0xa8, 2);
        e.mem.set_u8(light + 0x9d, 2);
        e.mem.set_f32(light + 0xc4, 0.75);
        vec![entry, light, 5]
    })
    .run()
    .assert_same();

    let configure = |diff: Diff| {
        diff.family(&SHADER)
            .goes_by_address(&[MAP_REMOVE_ALL, NI_FREE])
            .inputs(&[Input::Of(&[0, 1])])
            .setup(|e, c| {
                setup_tex_light(e);
                let map = e.mem.alloc(0x14);
                let block = e.mem.alloc(0x10);
                e.mem.set_u32(map + 8, block);
                vec![map, c.word(0)]
            })
    };
    Diff::new(entry!(0x00e8_b4e0, lm::light_map_base_deleting_destructor(Ptr, u32) -> Ptr))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e8_b520, lm::light_map_deleting_destructor(Ptr, u32) -> Ptr))
        .with(configure)
        .run()
        .assert_same();

    Diff::new(entry!(0x00e8_b560, lm::light_manager_disable_all(Ptr)))
        .family(&SHADER)
        .goes_by_address(&[LOCK_ACQUIRE])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            setup_tex_light(e);
            let dev = e.mem.alloc(8);
            e.mem.set_u32(dev, OBJ_VT);
            let this = e.mem.alloc(0x23c);
            e.mem.set_u32(this + 0x1c, dev);
            e.mem.set_u32(this + 0x24, 0x77);
            if c.word(0) != 0 {
                let ent = e.mem.alloc(0x74);
                e.mem.set_u32(ent + 0x6c, 3);
                e.mem.set_u8(ent + 0x71, 1);
                let light = e.mem.alloc(0xf4);
                e.mem.set_u32(light + 0xec, ent);
                let node = e.mem.alloc(0xc);
                e.mem.set_u32(node + 8, light);
                e.mem.set_u32(this + 0x10, node);
                e.mem.set_u32(this + 0x14, node);
                e.mem.set_u32(this + 0x18, 1);
            }
            vec![this]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00e8_b5f0, lm::light_list_add_head(Ptr, Ptr)))
        .family(&SHADER)
        .goes_by_address(&[ALLOCATE_NODE])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            setup_tex_light(e);
            let list = e.mem.alloc(0xc);
            if c.word(0) != 0 {
                let old = e.mem.alloc(0xc);
                e.mem.set_u32(list, old);
                e.mem.set_u32(list + 4, old);
                e.mem.set_u32(list + 8, 1);
            }
            let item = e.mem.alloc(4);
            e.mem.set_u32(item, 0xabcd);
            vec![list, item]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00e8_b630, lm::light_manager_destruct(Ptr)))
        .family(&SHADER)
        .goes_by_address(&[
            MAP_FIRST_POS,
            MAP_REMOVE_AT,
            NI_DELETE,
            LOCK_ACQUIRE,
            MAP_REMOVE_ALL,
            NI_FREE,
        ])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            setup_tex_light(e);
            let dev = e.mem.alloc(8);
            e.mem.set_u32(dev, OBJ_VT);
            let this = e.mem.alloc(0x23c);
            e.mem.set_u32(this, OBJ_VT);
            let buckets = e.mem.alloc(0x10);
            e.mem.set_u32(this + 4, 4);
            e.mem.set_u32(this + 8, buckets);
            e.mem.set_u32(this + 0x1c, dev);
            if c.word(0) != 0 {
                let ent = e.mem.alloc(0x74);
                e.mem.set_u32(ent + 0x6c, 2);
                let light = e.mem.alloc(0xf4);
                e.mem.set_u32(light + 0xec, ent);
                let item = e.mem.alloc(0xc);
                e.mem.set_u32(item + 4, light);
                e.mem.set_u32(item + 8, ent);
                e.mem.set_u32(this + 0xc, 1);
                e.mem.set_u32(this + 0x3c, 1 << 2);
                e.register_double(MAP_FIRST_POS, move |_, _| item.into_ret());
                e.register(MAP_REMOVE_AT, |e, a| {
                    e.mem.set_u32(a[0] + 0xc, 0);
                    1u32.into_ret()
                });
                let node = e.mem.alloc(0xc);
                e.mem.set_u32(node + 8, light);
                e.mem.set_u32(this + 0x10, node);
                e.mem.set_u32(this + 0x14, node);
                e.mem.set_u32(this + 0x18, 1);
            }
            vec![this]
        })
        .goes_by_address(&[0x004e_d900])
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00e8_b740,
        lm::light_manager_apply_effects(Ptr, u32)
    ))
    .family(&SHADER)
    .goes_by_address(&[
        NI_NEW,
        MEMSET,
        MAP_SET_AT,
        ALLOCATE_NODE,
        LOCK_ACQUIRE,
        LIST_REMOVE_TAIL,
    ])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2]), Input::F32, Input::F32])
    .float_sweep(10)
    .setup(|e, c| {
        setup_tex_light(e);
        let dev = e.mem.alloc(8);
        e.mem.set_u32(dev, OBJ_VT);
        let rs = e.mem.alloc(8);
        e.mem.set_u32(rs, OBJ_VT);
        let this = e.mem.alloc(0x23c);
        e.mem.set_u32(this + 0x1c, dev);
        e.mem.set_u32(this + 0x20, rs);
        let mode = c.word(0);
        e.mem.set_u8(this + 0x2d, u8::from(mode != 0));
        // Existing active lights on manager's list (to test stale head/middle/tail removal).
        let stale_ent = e.mem.alloc(0x74);
        e.mem.set_u32(stale_ent + 0x6c, 9);
        e.mem.set_u8(stale_ent + 0x71, 1);
        let stale_light = e.mem.alloc(0xf4);
        e.mem.set_u32(stale_light + 0xec, stale_ent);
        let n0 = e.mem.alloc(0xc);
        let n1 = e.mem.alloc(0xc);
        let n2 = e.mem.alloc(0xc);
        e.mem.set_u32(n0, n1);
        e.mem.set_u32(n1, n2);
        e.mem.set_u32(n1 + 4, n0);
        e.mem.set_u32(n2 + 4, n1);
        for n in [n0, n1, n2] {
            e.mem.set_u32(n + 8, stale_light);
        }
        e.mem.set_u32(this + 0x10, n0);
        e.mem.set_u32(this + 0x14, n2);
        e.mem.set_u32(this + 0x18, 3);
        if mode == 0 {
            return vec![this, 0];
        }
        // State with ambient + positioned (new & existing) + dim + off lights.
        let amb = e.mem.alloc(0x120);
        e.mem.set_u8(amb + 0x9c, 1);
        e.mem.set_u8(amb + 0x9d, 0);
        e.mem.set_u32(amb + 0xc4, 0.8f32.to_bits());
        e.mem.set_u32(amb + 0xc8, c.f32(1).abs().min(2.0).to_bits());
        e.mem.set_u32(amb + 0xcc, c.f32(2).abs().min(2.0).to_bits());
        e.mem.set_u32(amb + 0xd0, 0.35f32.to_bits());
        let pt = e.mem.alloc(0x120);
        e.mem.set_u8(pt + 0x9c, 1);
        e.mem.set_u8(pt + 0x9d, 2);
        e.mem.set_u32(pt + 0xa8, 3);
        e.mem.set_f32(pt + 0xc4, 1.0);
        if mode == 2 {
            let ex = e.mem.alloc(0x74);
            e.mem.set_u32(ex + 0x6c, 4);
            e.mem.set_u32(pt + 0xec, ex);
        }
        let dim = e.mem.alloc(0x120);
        e.mem.set_u8(dim + 0x9c, 1);
        e.mem.set_f32(dim + 0xc4, 0.001);
        let off_l = e.mem.alloc(0x120);
        let i0 = e.mem.alloc(8);
        let i1 = e.mem.alloc(8);
        let i2 = e.mem.alloc(8);
        let i3 = e.mem.alloc(8);
        e.mem.set_u32(i0, i1);
        e.mem.set_u32(i0 + 4, amb);
        e.mem.set_u32(i1, i2);
        e.mem.set_u32(i1 + 4, pt);
        e.mem.set_u32(i2, i3);
        e.mem.set_u32(i2 + 4, dim);
        e.mem.set_u32(i3 + 4, off_l);
        let state = e.mem.alloc(0x10);
        e.mem.set_u32(state + 0xc, i0);
        vec![this, state]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_bae0,
        lm::light_manager_construct(Ptr, u32, u32) -> Ptr
    ))
    .family(&SHADER)
    .goes_by_address(&[NI_ALLOC, MEMSET])
    .setup(|e, _| {
        setup_tex_light(e);
        let lib = e.mem.alloc(8);
        e.mem.set_u32(lib, OBJ_VT);
        let dev = e.mem.alloc(8);
        e.mem.set_u32(dev, OBJ_VT);
        vec![e.mem.alloc(0x23c), lib, dev]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_bb70,
        lm::light_manager_setup_lighting(Ptr, u32, u32, u32)
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6]), Input::Flag])
    .setup(|e, c| {
        setup_tex_light(e);
        let rs = e.mem.alloc(8);
        e.mem.set_u32(rs, OBJ_VT);
        let this = e.mem.alloc(0x23c);
        e.mem.set_u32(this + 0x20, rs);
        e.mem.set_u32(this + 0x24, u32::MAX);
        e.mem.set_u32(this + 0x34, 1);
        let obj = e.mem.alloc(0x10);
        e.mem.set_u32(obj + 8, u32::from(c.word(0) == 0));
        let arr = e.mem.alloc(4);
        e.mem.set_u32(arr, obj);
        let prop = e.mem.alloc(0x28);
        e.mem
            .set_u16(prop + 0x18, if c.word(0) == 0 { 0 } else { 2 });
        e.mem.set_u32(prop + 0x20, arr);
        let second = if c.word(0) >= 2 {
            let s = e.mem.alloc(0x20);
            let flags: u16 = match c.word(0) {
                2 => 1 << 4,
                3 => 0,
                4 => 1 << 3,
                5 => (1 << 3) | (2 << 4),
                _ => (1 << 3) | (3 << 4),
            };
            e.mem.set_u16(s + 0x18, flags);
            s
        } else {
            0
        };
        if c.word(1) != 0 {
            e.mem.set_u32(this + 0x28, 0);
            e.mem.set_u8(this + 0x2c, 1);
        } else {
            e.mem.set_u32(this + 0x28, u32::MAX);
        }
        vec![this, 0, prop, second]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_bd40,
        lm::light_manager_remove_light(Ptr, u32)
    ))
    .family(&SHADER)
    .goes_by_address(&[MAP_REMOVE_AT, LIST_REMOVE_ITEM, NI_DELETE])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .goes_by_address(&[0x00a5_3c30])
    .setup(|e, c| {
        setup_tex_light(e);
        let dev = e.mem.alloc(8);
        e.mem.set_u32(dev, OBJ_VT);
        let this = e.mem.alloc(0x23c);
        e.mem.set_u32(this + 0x1c, dev);
        let ent = e.mem.alloc(0x74);
        e.mem.set_u32(ent + 0x6c, 5);
        e.mem.set_u32(this + 0x3c, 1 << 5);
        let light = e.mem.alloc(0xf4);
        let mode = c.word(0);
        if mode == 0 {
            e.mem.set_u32(light + 0xec, ent);
        }
        e.register_double(MAP_GET_AT, move |e, a| {
            if mode == 1 {
                e.mem.set_u32(a[2], ent);
                1u32.into_ret()
            } else {
                0u32.into_ret()
            }
        });
        vec![this, light]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_be20,
        lm::light_manager_remove_all_lights(Ptr)
    ))
    .family(&SHADER)
    .goes_by_address(&[
        MAP_REMOVE_AT,
        LIST_REMOVE_TAIL,
        LIST_REMOVE_HEAD,
        LOCK_ACQUIRE,
        NI_DELETE,
    ])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_tex_light(e);
        let dev = e.mem.alloc(8);
        e.mem.set_u32(dev, OBJ_VT);
        let this = e.mem.alloc(0x23c);
        e.mem.set_u32(this, OBJ_VT);
        e.mem.set_u32(this + 0x1c, dev);
        let buckets = e.mem.alloc(0x10);
        e.mem.set_u32(this + 4, 4);
        e.mem.set_u32(this + 8, buckets);
        let l0 = e.mem.alloc(0xf4);
        let e0 = e.mem.alloc(0x74);
        e.mem.set_u32(e0 + 0x6c, 1);
        let l1 = e.mem.alloc(0xf4);
        let e1 = e.mem.alloc(0x74);
        e.mem.set_u32(e1 + 0x6c, 2);
        let it0 = e.mem.alloc(0xc);
        let it1 = e.mem.alloc(0xc);
        e.mem.set_u32(it0 + 4, l0);
        e.mem.set_u32(it0 + 8, e0);
        e.mem.set_u32(it1 + 4, l1);
        e.mem.set_u32(it1 + 8, if c.word(0) == 0 { 0 } else { e1 });
        e.mem.set_u32(buckets, it0);
        e.register_double(OBJ_SLOT_BASE + 4, move |_, a| {
            if a[1] == l0 { 0u32 } else { 2u32 }.into_ret()
        });
        e.mem.set_u32(buckets + 8, it1);
        let n0 = e.mem.alloc(0xc);
        let n1 = e.mem.alloc(0xc);
        let n2 = e.mem.alloc(0xc);
        e.mem.set_u32(n0, n1);
        e.mem.set_u32(n1, n2);
        e.mem.set_u32(n1 + 4, n0);
        e.mem.set_u32(n2 + 4, n1);
        match c.word(0) {
            0 => e.mem.set_u32(n0 + 8, l0),
            1 => e.mem.set_u32(n1 + 8, l0),
            _ => e.mem.set_u32(n2 + 8, l0),
        }
        e.mem.set_u32(this + 0x10, n0);
        e.mem.set_u32(this + 0x14, n2);
        e.mem.set_u32(this + 0x18, 3);
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00e8_bf80, lm::increment_field_3c(Ptr)))
        .family(&SHADER)
        .setup(|e, _| {
            let p = e.mem.alloc(0x44);
            e.mem.set_u32(p + 0x3c, 7);
            vec![p]
        })
        .run()
        .assert_same();
}
