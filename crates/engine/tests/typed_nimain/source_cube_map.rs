//! Differential tests for `NiSourceCubeMap` (`gamebryo-035`, 17 functions; `00a5fe30` excluded).

use super::math_world::{
    make_stream, make_viewer_strings, object_viewer_doubles, object_world, register_stream_doubles,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::layout::NiPixelData;
use engine_typed::nimain::{source_cube_map, NIMAIN};
use std::cell::Cell;
use std::rc::Rc;

const SOURCE_CUBE_MAP_RTTI: u32 = 0x011f_4454;
const SOURCE_CUBE_MAP_VTABLE: u32 = 0x0109_babc;
const SOURCE_CUBE_MAP_SIZE: u32 = 0x4c;
const EMPTY_FIXED_STRING: u32 = 0x0109_b220;
const EMPTY_HANDLE: u32 = 0x5151_0100;
const RENDERER_INSTANCE: u32 = 0x011f_4748;
const LOAD_AT_ONCE: u32 = 0x011a_9594;
const IMAGE_CONVERTER_SLOT: u32 = 0x011f_4a7c;
const PLATFORM_DIRECTORY: u32 = 0x011f_4a78;

const ARRAY_SET_AT: u32 = 0x0096_ae90;
const FIXED_STRING_ASSIGN: u32 = 0x00a2_e750;
const BASE_LOAD_BINARY: u32 = 0x00a4_7350;
const BASE_LINK_OBJECT: u32 = 0x00a4_7360;
const STANDARDIZE_FILE_PATH: u32 = 0x00a5_7500;
const TEXTURE_LIST_ADD: u32 = 0x00a5_f7b0;
const NI_TEXTURE_DESTRUCTOR: u32 = 0x00a5_f800;
const POINTER_ASSIGN: u32 = 0x00a5_f860;
const BASE_SAVE_BINARY: u32 = 0x00a5_d7b0;
const BASE_REGISTER_STREAMABLES: u32 = 0x00a6_2130;
const BASE_IS_EQUAL: u32 = 0x00a6_2140;
const STREAM_GET_OBJECT: u32 = 0x00a6_3430;
const STREAM_GET_COUNT: u32 = 0x00a6_3460;
const STREAM_SET_COUNT: u32 = 0x00a6_4700;
const STREAM_LOAD_C_STRING: u32 = 0x00a6_4ce0;
const NI_ALLOC: u32 = 0x00aa_1070;
const NI_FREE: u32 = 0x00aa_10f0;
const NI_NEW: u32 = 0x00aa_13e0;
const NI_SIZED_DELETE: u32 = 0x00aa_1460;
const FILE_ACCESS: u32 = 0x00aa_1a30;
const SEARCH_PATH_CONSTRUCT: u32 = 0x00aa_24d0;
const SEARCH_PATH_DESTRUCT: u32 = 0x00aa_24f0;
const SEARCH_PATH_SET_FILE_PATH: u32 = 0x00aa_2540;
const FILENAME_CONSTRUCT: u32 = 0x00aa_27d0;
const FILENAME_JOIN: u32 = 0x00aa_29d0;
const PATH_STANDARDIZE: u32 = 0x00aa_2a00;
const MEMCPY: u32 = 0x00ec_44d0;
const STRCPY_S: u32 = 0x00ec_65a6;
const STRNCPY_S: u32 = 0x00ec_8d5f;

const FAKE_DELETE_0: u32 = 0x00ff_73c0;
const FAKE_DELETE_THIS: u32 = 0x00ff_73c4;
const FAKE_LOAD_FROM_FILE: u32 = 0x00ff_73c8;
const FAKE_RENDERER_CUBE: u32 = 0x00ff_73cc;
const FAKE_CONVERTER_READ: u32 = 0x00ff_73d0;
const FAKE_SEARCH_RESET: u32 = 0x00ff_73d4;
const FAKE_SEARCH_NEXT: u32 = 0x00ff_73d8;
const FAKE_READ: u32 = 0x00ff_73dc;
const FAKE_WRITE: u32 = 0x00ff_73e0;
const FAKE_SAVE_LINK: u32 = 0x00ff_73e4;

fn make_handle(e: &mut Engine, count: u32, text: &[u8]) -> u32 {
    let block = e.mem.alloc(0x10 + text.len() as u32);
    e.mem.set_u32(block, count);
    e.mem.set_cstr(block + 8, text);
    block + 8
}

fn make_counted(e: &mut Engine, refs: u32) -> u32 {
    let vt = e.mem.alloc(0x10);
    e.mem.set_u32(vt, FAKE_DELETE_0);
    e.mem.set_u32(vt + 4, FAKE_DELETE_THIS);
    let obj = e.mem.alloc(0x20);
    e.mem.set_u32(obj, vt);
    e.mem.set_u32(obj + 4, refs);
    obj
}

fn make_face_pixel_data(e: &mut Engine, levels: u32, fill: u8) -> u32 {
    let vt = e.mem.alloc(0x10);
    e.mem.set_u32(vt + 4, FAKE_DELETE_THIS);
    let pd = e.mem.alloc(0x74);
    e.mem.set_u32(pd, vt);
    e.mem.set_u32(pd + 4, 2);
    // Pixel format at +8: bpp = 32 (4 bytes/pixel), kind = 1 (RGBA) so sized_constructor succeeds.
    e.mem.set_u8(pd + 8 + 1, 32);
    e.mem.set_u32(pd + 8 + 4, 1);
    let widths = e.mem.alloc(8);
    let heights = e.mem.alloc(8);
    let offsets = e.mem.alloc(12);
    let pixels = e.mem.alloc(32);
    e.mem.set_u32(widths, 2);
    e.mem.set_u32(heights, 2);
    e.mem.set_u32(offsets, 0);
    e.mem.set_u32(offsets + 4, 16);
    e.mem.set_u32(offsets + 8, 20);
    for i in 0..20 {
        e.mem.set_u8(pixels + i, fill.wrapping_add(i as u8));
    }
    e.mem.set_u32(pd + 0x50, pixels);
    e.mem.set_u32(pd + 0x54, widths);
    e.mem.set_u32(pd + 0x58, heights);
    e.mem.set_u32(pd + 0x5c, offsets);
    e.mem.set_u32(pd + 0x60, levels);
    e.mem.set_u32(pd + 0x64, 1);
    pd
}

fn make_search_path(e: &mut Engine) -> u32 {
    let vt = e.mem.alloc(0x10);
    e.mem.set_u32(vt + 4, FAKE_SEARCH_RESET);
    e.mem.set_u32(vt + 8, FAKE_SEARCH_NEXT);
    let sp = e.mem.alloc(0x210);
    e.mem.set_u32(sp, vt);
    sp
}

fn make_renderer(e: &mut Engine) -> u32 {
    let vt = e.mem.alloc(0x150);
    e.mem.set_u32(vt + 0x144, FAKE_RENDERER_CUBE);
    let r = e.mem.alloc(0x10);
    e.mem.set_u32(r, vt);
    r
}

fn setup_world(e: &mut Engine) {
    object_world(e);
    object_viewer_doubles(e);
    register_stream_doubles(e);
    e.map(0x011a_9000, 0x1000);
    e.mem.set_u32(EMPTY_FIXED_STRING, EMPTY_HANDLE);
    e.mem.set_cstr(EMPTY_HANDLE, b"");
    e.mem.set_cstr(0x5151_0250, b"NiSourceTexture");
    e.mem.set_u32(0x011f_444c, 0x5151_0250);
    e.mem.set_cstr(0x5151_0260, b"NiSourceCubeMap");
    e.mem.set_u32(SOURCE_CUBE_MAP_RTTI, 0x5151_0260);
    e.mem.set_cstr(0x0109_ba9c, b"File:");
    e.mem.set_u32(PLATFORM_DIRECTORY, 0);
    e.mem.set_u8(LOAD_AT_ONCE, 0);
    e.mem.set_u32(RENDERER_INSTANCE, 0);

    // Map cube map vtable at 0x0109_babc.
    e.map(SOURCE_CUBE_MAP_VTABLE, 0xb0);
    e.mem.set_u32(SOURCE_CUBE_MAP_VTABLE, FAKE_DELETE_0);
    e.mem.set_u32(SOURCE_CUBE_MAP_VTABLE + 4, FAKE_DELETE_THIS);
    e.mem
        .set_u32(SOURCE_CUBE_MAP_VTABLE + 0xa4, FAKE_LOAD_FROM_FILE);

    e.register(NI_NEW, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register(NI_FREE, |_, _| Ret::default());
    e.register(NI_SIZED_DELETE, |_, _| Ret::default());
    e.register(TEXTURE_LIST_ADD, |_, _| Ret::default());
    e.register(NI_TEXTURE_DESTRUCTOR, |_, _| Ret::default());
    e.register(POINTER_ASSIGN, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        a[0].into_ret()
    });
    e.register(STANDARDIZE_FILE_PATH, |_, _| Ret::default());
    e.register(FIXED_STRING_ASSIGN, |_, a| a[0].into_ret());
    e.register(BASE_LOAD_BINARY, |_, _| Ret::default());
    e.register(BASE_LINK_OBJECT, |_, _| Ret::default());
    e.register(BASE_SAVE_BINARY, |_, _| Ret::default());
    e.register(BASE_REGISTER_STREAMABLES, |_, _| 1u32.into_ret());
    e.register(BASE_IS_EQUAL, |_, _| 1u32.into_ret());
    e.register(STREAM_GET_COUNT, |_, _| 0u32.into_ret());
    e.register(STREAM_GET_OBJECT, |_, _| 0u32.into_ret());
    e.register(STREAM_SET_COUNT, |_, _| Ret::default());
    e.register(STREAM_LOAD_C_STRING, |e, a| {
        let p = e.mem.alloc(8);
        e.mem.set_cstr(p, b"f.dds");
        e.mem.set_u32(a[1], p);
        Ret::default()
    });
    e.register(FILE_ACCESS, |_, _| 0u32.into_ret());
    e.register(SEARCH_PATH_CONSTRUCT, |e, a| {
        let vt = e.mem.alloc(0x10);
        e.mem.set_u32(vt + 4, FAKE_SEARCH_RESET);
        e.mem.set_u32(vt + 8, FAKE_SEARCH_NEXT);
        e.mem.set_u32(a[0], vt);
        a[0].into_ret()
    });
    e.register(SEARCH_PATH_DESTRUCT, |_, _| Ret::default());
    e.register(SEARCH_PATH_SET_FILE_PATH, |_, _| Ret::default());
    e.register(FILENAME_CONSTRUCT, |_, a| a[0].into_ret());
    e.register(FILENAME_JOIN, |_, _| Ret::default());
    e.register(PATH_STANDARDIZE, |_, _| 1u32.into_ret());
    e.register(MEMCPY, |e, a| {
        let bytes = e.mem.bytes(a[1], a[2]);
        e.mem.write(a[0], &bytes);
        a[0].into_ret()
    });
    e.register(STRCPY_S, |e, a| {
        let mut i = 0u32;
        loop {
            let b = e.mem.u8(a[2] + i);
            e.mem.set_u8(a[0] + i, b);
            if b == 0 || i + 1 >= a[1] {
                break;
            }
            i += 1;
        }
        0u32.into_ret()
    });
    e.register(STRNCPY_S, |e, a| {
        for i in 0..a[3].min(a[1].saturating_sub(1)) {
            let b = e.mem.u8(a[2] + i);
            e.mem.set_u8(a[0] + i, b);
            if b == 0 {
                break;
            }
        }
        0u32.into_ret()
    });
    e.register(FAKE_DELETE_0, |_, _| Ret::default());
    e.register(FAKE_DELETE_THIS, |_, _| Ret::default());
    e.register(FAKE_LOAD_FROM_FILE, |_, _| Ret::default());
    e.register(FAKE_RENDERER_CUBE, |_, _| 1u32.into_ret());
    e.register(FAKE_CONVERTER_READ, |_, _| 0u32.into_ret());
    e.register(FAKE_SEARCH_RESET, |_, _| Ret::default());
    e.register(FAKE_SEARCH_NEXT, |_, _| 0u32.into_ret());
    e.register(FAKE_READ, |_, a| a[2].into_ret());
    e.register(FAKE_WRITE, |_, a| a[2].into_ret());
    e.register(FAKE_SAVE_LINK, |_, _| Ret::default());
}

#[test]
fn source_cube_map_rtti_renderer_streamables_save_equal_destroy() {
    Diff::new(entry!(0x00a6_0cb0, source_cube_map::get_rtti() -> Ptr))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a6_0800,
        source_cube_map::create_renderer_data(Ptr) -> bool
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_world(e);
        let map = e.mem.alloc(SOURCE_CUBE_MAP_SIZE);
        let file = make_counted(e, 1);
        e.mem.set_u32(map + 0x44, file);
        if c.word(0) != 0 {
            let r = make_renderer(e);
            e.mem.set_u32(RENDERER_INSTANCE, r);
            if c.word(0) == 2 {
                e.register(FAKE_RENDERER_CUBE, |_, _| 0u32.into_ret());
            }
        }
        vec![map]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_0850,
        source_cube_map::register_streamables(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[BASE_REGISTER_STREAMABLES])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_world(e);
        let ok = c.word(0);
        e.register_double(BASE_REGISTER_STREAMABLES, move |_, _| ok.into_ret());
        let map = e.mem.alloc(SOURCE_CUBE_MAP_SIZE);
        let stream = make_stream(e, 0x1402_0004, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        vec![map, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a6_0870, source_cube_map::save_binary(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[BASE_SAVE_BINARY])
        .control_words(&[MAIN_THREAD])
        .setup(|e, _| {
            setup_world(e);
            let map = e.mem.alloc(SOURCE_CUBE_MAP_SIZE);
            let stream = make_stream(e, 0x1402_0004, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            vec![map, stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a6_0880,
        source_cube_map::is_equal(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[BASE_IS_EQUAL])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_world(e);
        let a = e.mem.alloc(SOURCE_CUBE_MAP_SIZE);
        let b = e.mem.alloc(SOURCE_CUBE_MAP_SIZE);
        e.mem.set_u32(a + 0x30, EMPTY_HANDLE);
        e.mem.set_u32(b + 0x30, EMPTY_HANDLE);
        match c.word(0) {
            0 => {}
            1 => e.register(BASE_IS_EQUAL, |_, _| 0u32.into_ret()),
            _ => e.mem.set_u8(b + 0x40, 1),
        }
        vec![a, b]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_08c0,
        source_cube_map::load_pixel_data_from_file(Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[POINTER_ASSIGN])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_world(e);
        let conv_vt = e.mem.alloc(0x20);
        e.mem.set_u32(conv_vt + 0x0c, FAKE_CONVERTER_READ);
        let conv = e.mem.alloc(0x10);
        e.mem.set_u32(conv, conv_vt);
        e.mem.set_u32(IMAGE_CONVERTER_SLOT, conv);
        let map = e.mem.alloc(SOURCE_CUBE_MAP_SIZE);
        let h = make_handle(e, 1, b"cube.dds");
        e.mem
            .set_u32(map + 0x34, if c.word(0) == 1 { EMPTY_HANDLE } else { h });
        if c.word(0) == 0 {
            e.mem.set_u32(map + 0x3c, 0x9999);
        }
        e.mem.set_u32(map + 0x44, 0x77);
        vec![map]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_0910,
        source_cube_map::destroy_app_pixel_data(Ptr)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_world(e);
        let map = e.mem.alloc(SOURCE_CUBE_MAP_SIZE);
        if c.word(0) == 1 {
            let pd = make_counted(e, 1);
            e.mem.set_u32(map + 0x3c, pd);
        }
        vec![map]
    })
    .run()
    .assert_same();
}

#[test]
fn source_cube_map_load_faces_and_link_object() {
    Diff::new(entry!(
        0x00a6_0940,
        source_cube_map::load_from_pixel_data(
            Ptr,
            Ptr<NiPixelData>,
            Ptr<NiPixelData>,
            Ptr<NiPixelData>,
            Ptr<NiPixelData>,
            Ptr<NiPixelData>,
            Ptr<NiPixelData>,
        )
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_NEW, NI_ALLOC, MEMCPY])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_world(e);
        let map = e.mem.alloc(SOURCE_CUBE_MAP_SIZE);
        let old = make_counted(e, 1);
        e.mem.set_u32(map + 0x3c, old);
        let levels = if c.word(0) == 1 { 2 } else { 0 };
        let mut args = vec![map];
        for i in 0..6u8 {
            args.push(make_face_pixel_data(e, levels, i * 10));
        }
        args
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a6_0ba0, source_cube_map::link_object(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[BASE_LINK_OBJECT, POINTER_ASSIGN, NI_NEW, NI_ALLOC, MEMCPY])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            setup_world(e);
            let map = e.mem.alloc(SOURCE_CUBE_MAP_SIZE);
            let ver = if c.word(0) == 2 {
                0x0a03_0006
            } else {
                0x0a03_0005
            };
            let stream = make_stream(e, ver, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            if c.word(0) == 0 {
                let faces: Vec<u32> = (0..6u8).map(|i| make_face_pixel_data(e, 1, i)).collect();
                let idx = Rc::new(Cell::new(0usize));
                e.register(STREAM_GET_COUNT, |_, _| 6u32.into_ret());
                e.register_double(STREAM_GET_OBJECT, move |_, _| {
                    let i = idx.get();
                    idx.set(i + 1);
                    faces[i % 6].into_ret()
                });
            } else if c.word(0) == 1 {
                e.mem.set_u32(map + 0x3c, 0x5555);
                e.register(STREAM_GET_COUNT, |_, _| 5u32.into_ret());
            }
            vec![map, stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a6_0cc0,
        source_cube_map::load_from_files(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[
        NI_ALLOC,
        NI_FREE,
        NI_NEW,
        FILE_ACCESS,
        SEARCH_PATH_SET_FILE_PATH,
        FILENAME_CONSTRUCT,
        FILENAME_JOIN,
        PATH_STANDARDIZE,
        MEMCPY,
        STRCPY_S,
        STRNCPY_S,
    ])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_world(e);
        let conv_vt = e.mem.alloc(0x20);
        e.mem.set_u32(conv_vt + 0x0c, FAKE_CONVERTER_READ);
        let conv = e.mem.alloc(0x10);
        e.mem.set_u32(conv, conv_vt);
        e.mem.set_u32(IMAGE_CONVERTER_SLOT, conv);
        let map = e.mem.alloc(SOURCE_CUBE_MAP_SIZE);
        let sp = make_search_path(e);
        if c.word(0) == 1 {
            let faces: Vec<u32> = (0..6u8).map(|i| make_face_pixel_data(e, 1, i)).collect();
            let fidx = Rc::new(Cell::new(0usize));
            e.register(FAKE_SEARCH_NEXT, |e, a| {
                e.mem.set_cstr(a[1], b"face.dds");
                1u32.into_ret()
            });
            e.register(FILE_ACCESS, |_, _| 1u32.into_ret());
            e.register_double(FAKE_CONVERTER_READ, move |_, _| {
                let i = fidx.get();
                fidx.set(i + 1);
                faces[i % 6].into_ret()
            });
        }
        let mut args = vec![map];
        for _ in 0..6 {
            let n = e.mem.alloc(16);
            e.mem.set_cstr(n, b"face.dds");
            args.push(n);
        }
        args.push(sp);
        args
    })
    .run()
    .assert_same();
}

#[test]
fn source_cube_map_factories_destructor_load_and_viewer() {
    Diff::new(entry!(0x00a6_0f30, source_cube_map::create_object() -> Ptr))
        .family(&NIMAIN)
        .goes_by_address(&[NI_NEW, TEXTURE_LIST_ADD])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            setup_world(e);
            if c.word(0) == 0 {
                e.register(NI_NEW, |_, _| 0u32.into_ret());
            }
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a6_0f60,
        source_cube_map::create_from_file(Ptr, Ptr, Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[
        NI_NEW,
        TEXTURE_LIST_ADD,
        STANDARDIZE_FILE_PATH,
        FILENAME_CONSTRUCT,
        FILENAME_JOIN,
        STRCPY_S,
    ])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_world(e);
        e.mem.set_u8(LOAD_AT_ONCE, u8::from(c.word(0) != 0));
        let r = make_renderer(e);
        if c.word(0) == 2 {
            e.register(FAKE_RENDERER_CUBE, |_, _| 0u32.into_ret());
        }
        let h = make_handle(e, 1, b"sky.dds");
        let name_slot = e.mem.alloc(4);
        e.mem.set_u32(name_slot, h);
        let prefs = e.mem.alloc(12);
        e.mem.set_u32(prefs, 1);
        e.mem.set_u32(prefs + 4, 2);
        e.mem.set_u32(prefs + 8, 3);
        vec![name_slot, r, prefs]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_1040,
        source_cube_map::create_from_file_extra(Ptr, u32, Ptr, Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[
        NI_NEW,
        TEXTURE_LIST_ADD,
        STANDARDIZE_FILE_PATH,
        FILENAME_CONSTRUCT,
        FILENAME_JOIN,
        STRCPY_S,
    ])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_world(e);
        let r = make_renderer(e);
        if c.word(0) == 0 {
            e.register(FAKE_RENDERER_CUBE, |_, _| 0u32.into_ret());
        }
        let h = make_handle(e, 1, b"sky2.dds");
        let name_slot = e.mem.alloc(4);
        e.mem.set_u32(name_slot, h);
        let prefs = e.mem.alloc(12);
        vec![name_slot, 0x42, r, prefs]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_1120,
        source_cube_map::create_from_files(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, u32, Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[
        NI_NEW,
        NI_ALLOC,
        NI_FREE,
        TEXTURE_LIST_ADD,
        FILE_ACCESS,
        SEARCH_PATH_CONSTRUCT,
        SEARCH_PATH_DESTRUCT,
        SEARCH_PATH_SET_FILE_PATH,
        FILENAME_CONSTRUCT,
        FILENAME_JOIN,
        PATH_STANDARDIZE,
        MEMCPY,
        STRCPY_S,
        STRNCPY_S,
    ])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        setup_world(e);
        let conv_vt = e.mem.alloc(0x20);
        e.mem.set_u32(conv_vt + 0x0c, FAKE_CONVERTER_READ);
        let conv = e.mem.alloc(0x10);
        e.mem.set_u32(conv, conv_vt);
        e.mem.set_u32(IMAGE_CONVERTER_SLOT, conv);
        let r = if c.word(0) == 0 { 0 } else { make_renderer(e) };
        if c.word(0) >= 2 {
            let faces: Vec<u32> = (0..6u8).map(|i| make_face_pixel_data(e, 1, i)).collect();
            let fidx = Rc::new(Cell::new(0usize));
            e.register(FAKE_SEARCH_NEXT, |e, a| {
                e.mem.set_cstr(a[1], b"f.dds");
                1u32.into_ret()
            });
            e.register(FILE_ACCESS, |_, _| 1u32.into_ret());
            e.register_double(FAKE_CONVERTER_READ, move |_, _| {
                let i = fidx.get();
                fidx.set(i + 1);
                faces[i % 6].into_ret()
            });
            if c.word(0) == 3 {
                e.register(FAKE_RENDERER_CUBE, |_, _| 0u32.into_ret());
            }
        }
        let prefs = e.mem.alloc(12);
        let mut args = Vec::new();
        for _ in 0..6 {
            let n = e.mem.alloc(16);
            e.mem.set_cstr(n, b"f.dds");
            args.push(n);
        }
        args.push(r);
        args.push(0);
        args.push(prefs);
        args
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_1250,
        source_cube_map::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_TEXTURE_DESTRUCTOR, NI_FREE, NI_SIZED_DELETE])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_world(e);
        let map = e.mem.alloc(SOURCE_CUBE_MAP_SIZE);
        e.mem.set_u32(map + 0x30, EMPTY_HANDLE);
        e.mem.set_u32(map + 0x34, EMPTY_HANDLE);
        let pd = make_counted(e, 1);
        e.mem.set_u32(map + 0x3c, pd);
        e.mem.set_u32(map + 8, EMPTY_HANDLE);
        vec![map, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a6_12a0, source_cube_map::load_binary(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[
            BASE_LOAD_BINARY,
            NI_ALLOC,
            NI_FREE,
            NI_NEW,
            FILE_ACCESS,
            FIXED_STRING_ASSIGN,
            SEARCH_PATH_SET_FILE_PATH,
            FILENAME_CONSTRUCT,
            FILENAME_JOIN,
            PATH_STANDARDIZE,
            MEMCPY,
            STRCPY_S,
            STRNCPY_S,
        ])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            setup_world(e);
            let map = make_counted(e, 2);
            e.mem.set_u32(map + 0x30, EMPTY_HANDLE);
            e.mem.set_u32(map + 0x34, EMPTY_HANDLE);
            let ver = if c.word(0) == 2 {
                0x0a03_0006
            } else {
                0x0a03_0005
            };
            let ext = u8::from(c.word(0) == 1);
            e.register_double(FAKE_READ, move |e, a| {
                if a[2] == 1 {
                    e.mem.set_u8(a[1], ext);
                } else if a[2] == 4 {
                    e.mem.set_u32(a[1], 3);
                }
                a[2].into_ret()
            });
            let stream = make_stream(e, ver, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            let sp = make_search_path(e);
            e.mem.set_u32(stream + 0x1e8, sp);
            vec![map, stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a6_1480,
        source_cube_map::get_viewer_strings(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC, ARRAY_SET_AT])
    .control_words(&[MAIN_THREAD])
    .setup(|e, _| {
        setup_world(e);
        let map = e.mem.alloc(SOURCE_CUBE_MAP_SIZE);
        e.mem.set_u32(map + 0x34, EMPTY_HANDLE);
        let strings = make_viewer_strings(e, 2, 4);
        vec![map, strings]
    })
    .run()
    .assert_same();
}
