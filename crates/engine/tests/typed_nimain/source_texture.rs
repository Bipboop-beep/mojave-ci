//! Differential tests for `NiSourceTexture` (`gamebryo-035`, 22 functions).

use super::math_world::{
    make_stream, make_viewer_strings, object_viewer_doubles, object_world, register_stream_doubles,
};
use crate::configure::Configure;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::source_texture::NiSourceTexture;
use engine_typed::nimain::{source_texture, NIMAIN};
use std::cell::Cell;
use std::rc::Rc;

const SOURCE_TEXTURE_RTTI: u32 = 0x011f_444c;
const SOURCE_TEXTURE_SIZE: u32 = 0x48;
const EMPTY_FIXED_STRING: u32 = 0x0109_b220;
const EMPTY_HANDLE: u32 = 0x5151_0100;
const RENDERER_INSTANCE: u32 = 0x011f_4748;
const CALL_AFTER_CREATE: u32 = 0x011f_4448;
const LOAD_AT_ONCE: u32 = 0x011a_9594;
const IMAGE_CONVERTER_SLOT: u32 = 0x011f_4a7c;
const PLATFORM_DIRECTORY: u32 = 0x011f_4a78;

const ARRAY_SET_AT: u32 = 0x0096_ae90;
const FIXED_STRING_ASSIGN: u32 = 0x00a2_e750;
const BASE_LOAD_BINARY: u32 = 0x00a4_7350;
const BASE_LINK_OBJECT: u32 = 0x00a4_7360;
const STANDARDIZE_FILE_PATH: u32 = 0x00a5_7500;
const FIXED_STRING_FROM: u32 = 0x00a5_b690;
const TEXTURE_LIST_ADD: u32 = 0x00a5_f7b0;
const NI_TEXTURE_DESTRUCTOR: u32 = 0x00a5_f800;
const POINTER_ASSIGN: u32 = 0x00a5_f860;
const BASE_SAVE_BINARY: u32 = 0x00a5_d7b0;
const BASE_REGISTER_STREAMABLES: u32 = 0x00a6_2130;
const BASE_IS_EQUAL: u32 = 0x00a6_2140;
const STREAM_SET_TEXTURE: u32 = 0x00a6_33b0;
const STREAM_GET_TEXTURE: u32 = 0x00a6_33d0;
const STREAM_GET_OBJECT: u32 = 0x00a6_3430;
const STREAM_GET_COUNT: u32 = 0x00a6_3460;
const STREAM_NEXT_PATH: u32 = 0x00a6_36b0;
const STREAM_SET_SEARCH_PATH: u32 = 0x00a6_36f0;
const STREAM_SET_COUNT: u32 = 0x00a6_4700;
const NI_ALLOC: u32 = 0x00aa_1070;
const NI_FREE: u32 = 0x00aa_10f0;
const NI_NEW: u32 = 0x00aa_13e0;
const NI_SIZED_DELETE: u32 = 0x00aa_1460;
const FILE_GET_FILE: u32 = 0x00aa_1a20;
const FILE_ACCESS: u32 = 0x00aa_1a30;
const FILENAME_CONSTRUCT: u32 = 0x00aa_27d0;
const FILENAME_JOIN: u32 = 0x00aa_29d0;
const HAVOK_REF_ASSIGN: u32 = 0x00c6_63d0;
const STRCPY_S: u32 = 0x00ec_65a6;

const FAKE_DELETE_0: u32 = 0x00ff_7380;
const FAKE_DELETE_THIS: u32 = 0x00ff_7384;
const FAKE_AFTER_CREATE: u32 = 0x00ff_7388;
const FAKE_LOAD_PIXELS: u32 = 0x00ff_738c;
const FAKE_GET_FILENAME: u32 = 0x00ff_7390;
const FAKE_RENDERER_CREATE: u32 = 0x00ff_7394;
const FAKE_CONVERTER_READ: u32 = 0x00ff_7398;
const FAKE_OBJ_REG_STREAM: u32 = 0x00ff_739c;
const FAKE_OBJ_IS_EQUAL: u32 = 0x00ff_73a0;
const FAKE_UPGRADE: u32 = 0x00ff_73a4;
const FAKE_DEGRADE: u32 = 0x00ff_73a8;
const FAKE_READ: u32 = 0x00ff_73ac;
const FAKE_WRITE: u32 = 0x00ff_73b0;
const FAKE_SAVE_LINK: u32 = 0x00ff_73b4;
const FAKE_STREAM_FOUND: u32 = 0x00ff_73b8;

fn make_handle(e: &mut Engine, count: u32, text: &[u8]) -> u32 {
    let block = e.mem.alloc(0x10 + text.len() as u32);
    e.mem.set_u32(block, count);
    e.mem.set_cstr(block + 8, text);
    block + 8
}

fn make_counted_obj(e: &mut Engine, refs: u32) -> u32 {
    let vt = e.mem.alloc(0x64);
    e.mem.set_u32(vt, FAKE_DELETE_0);
    e.mem.set_u32(vt + 0x04, FAKE_DELETE_THIS);
    e.mem.set_u32(vt + 0x54, FAKE_OBJ_REG_STREAM);
    e.mem.set_u32(vt + 0x5c, FAKE_OBJ_IS_EQUAL);
    let obj = e.mem.alloc(0x70);
    e.mem.set_u32(obj, vt);
    e.mem.set_u32(obj + 4, refs);
    obj
}

fn make_texture_vtable(e: &mut Engine) -> u32 {
    let vt = e.mem.alloc(0xb8);
    e.mem.set_u32(vt, FAKE_DELETE_0);
    e.mem.set_u32(vt + 0x04, FAKE_DELETE_THIS);
    e.mem.set_u32(vt + 0x9c, FAKE_GET_FILENAME);
    e.mem.set_u32(vt + 0xa8, FAKE_AFTER_CREATE);
    e.mem.set_u32(vt + 0xac, FAKE_LOAD_PIXELS);
    vt
}

fn setup_world(e: &mut Engine) {
    object_world(e);
    object_viewer_doubles(e);
    register_stream_doubles(e);
    e.map(0x011a_9000, 0x1000);
    e.mem.set_u32(EMPTY_FIXED_STRING, EMPTY_HANDLE);
    e.mem.set_cstr(EMPTY_HANDLE, b"");
    e.mem.set_cstr(0x5151_0250, b"NiSourceTexture");
    e.mem.set_u32(SOURCE_TEXTURE_RTTI, 0x5151_0250);
    e.mem.set_cstr(0x0109_ba9c, b"File:");
    e.mem.set_u32(PLATFORM_DIRECTORY, 0);
    e.mem.set_u8(LOAD_AT_ONCE, 0);
    e.mem.set_u8(CALL_AFTER_CREATE, 0);
    e.mem.set_u32(RENDERER_INSTANCE, 0);

    // Map NiSourceTexture vtable so construct/create virtual calls work.
    let vt = make_texture_vtable(e);
    e.map(0x0109_b9ec, 0xb8);
    let vt_bytes = e.mem.bytes(vt, 0xb8);
    e.mem.write(0x0109_b9ec, &vt_bytes);

    e.register(NI_NEW, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register(NI_FREE, |_, _| Ret::default());
    e.register(NI_SIZED_DELETE, |_, _| Ret::default());
    e.register(TEXTURE_LIST_ADD, |_, _| Ret::default());
    e.register(NI_TEXTURE_DESTRUCTOR, |_, _| Ret::default());
    e.register(POINTER_ASSIGN, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        a[0].into_ret()
    });
    e.register(HAVOK_REF_ASSIGN, |e, a| {
        let v = e.mem.u32(a[1]);
        e.mem.set_u32(a[0], v);
        a[0].into_ret()
    });
    e.register(STANDARDIZE_FILE_PATH, |_, _| Ret::default());
    e.register(FIXED_STRING_FROM, |e, a| {
        if a[0] == 0 {
            EMPTY_HANDLE.into_ret()
        } else {
            let s = e.mem.cstr(a[0]);
            make_handle(e, 1, &s).into_ret()
        }
    });
    e.register(FIXED_STRING_ASSIGN, |_, a| a[0].into_ret());
    e.register(BASE_LOAD_BINARY, |_, _| Ret::default());
    e.register(BASE_LINK_OBJECT, |_, _| Ret::default());
    e.register(BASE_SAVE_BINARY, |_, _| Ret::default());
    e.register(BASE_REGISTER_STREAMABLES, |_, _| 1u32.into_ret());
    e.register(BASE_IS_EQUAL, |_, _| 1u32.into_ret());
    e.register(STREAM_SET_TEXTURE, |_, _| Ret::default());
    e.register(STREAM_GET_TEXTURE, |_, _| Ret::default());
    e.register(STREAM_GET_OBJECT, |_, _| 0u32.into_ret());
    e.register(STREAM_GET_COUNT, |_, _| 0u32.into_ret());
    e.register(STREAM_NEXT_PATH, |_, _| 0u32.into_ret());
    e.register(STREAM_SET_SEARCH_PATH, |_, _| Ret::default());
    e.register(STREAM_SET_COUNT, |_, _| Ret::default());
    e.register(FILE_GET_FILE, |_, _| 0u32.into_ret());
    e.register(FILE_ACCESS, |_, _| 0u32.into_ret());
    e.register(FILENAME_CONSTRUCT, |_, a| a[0].into_ret());
    e.register(FILENAME_JOIN, |_, _| Ret::default());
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
    e.register(FAKE_DELETE_0, |_, _| Ret::default());
    e.register(FAKE_DELETE_THIS, |_, _| Ret::default());
    e.register(FAKE_AFTER_CREATE, |_, _| Ret::default());
    e.register(FAKE_LOAD_PIXELS, |_, _| 1u32.into_ret());
    e.register(FAKE_GET_FILENAME, |_, a| (a[0] + 0x30).into_ret());
    e.register(FAKE_RENDERER_CREATE, |_, _| 1u32.into_ret());
    e.register(FAKE_CONVERTER_READ, |_, _| 0u32.into_ret());
    e.register(FAKE_OBJ_REG_STREAM, |_, _| 1u32.into_ret());
    e.register(FAKE_OBJ_IS_EQUAL, |_, _| 1u32.into_ret());
    e.register(FAKE_UPGRADE, |_, _| Ret::default());
    e.register(FAKE_DEGRADE, |_, _| Ret::default());
    e.register(FAKE_READ, |_, a| a[2].into_ret());
    e.register(FAKE_WRITE, |_, a| a[2].into_ret());
    e.register(FAKE_SAVE_LINK, |_, _| Ret::default());
    e.register(FAKE_STREAM_FOUND, |_, _| Ret::default());
}

#[test]
fn source_texture_rtti_filename_and_dimensions() {
    Diff::new(entry!(0x00a5_fc80, source_texture::get_rtti() -> Ptr))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a5_fc90,
        source_texture::get_filename(Ptr<NiSourceTexture>) -> Ptr
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .setup(|e, _| vec![e.mem.alloc(SOURCE_TEXTURE_SIZE)])
    .run()
    .assert_same();

    let configure = |diff: Diff| {
        diff.family(&NIMAIN)
            .control_words(&[MAIN_THREAD])
            .inputs(&[Input::Of(&[0, 1, 2, 3])])
            .setup(|e, c| {
                setup_world(e);
                let tex = e.mem.alloc(SOURCE_TEXTURE_SIZE);
                match c.word(0) {
                    0 => {}
                    1 => {
                        let rd = e.mem.alloc(0x20);
                        e.mem.set_u32(rd + 0x0c, 256);
                        e.mem.set_u32(rd + 0x10, 128);
                        e.mem.set_u32(tex + 0x24, rd);
                    }
                    2 => {
                        let p = e.mem.alloc(0x70);
                        let w = e.mem.alloc(4);
                        let h = e.mem.alloc(4);
                        e.mem.set_u32(w, 64);
                        e.mem.set_u32(h, 32);
                        e.mem.set_u32(p + 0x64, w);
                        e.mem.set_u32(p + 0x68, h);
                        e.mem.set_u32(tex + 0x38, p);
                    }
                    _ => {
                        let pd = e.mem.alloc(0x74);
                        let w = e.mem.alloc(4);
                        let h = e.mem.alloc(4);
                        e.mem.set_u32(w, 16);
                        e.mem.set_u32(h, 8);
                        e.mem.set_u32(pd + 0x54, w);
                        e.mem.set_u32(pd + 0x58, h);
                        e.mem.set_u32(tex + 0x3c, pd);
                    }
                }
                vec![tex]
            })
    };
    Diff::new(entry!(
        0x00a5_f940,
        source_texture::get_width(Ptr<NiSourceTexture>) -> u32
    ))
    .with(configure)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a5_f970,
        source_texture::get_height(Ptr<NiSourceTexture>) -> u32
    ))
    .with(configure)
    .run()
    .assert_same();
}

#[test]
fn source_texture_renderer_data_preload_upgrade_degrade() {
    Diff::new(entry!(
        0x00a5_f8b0,
        source_texture::create_renderer_data(Ptr<NiSourceTexture>) -> bool
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        setup_world(e);
        let tex = e.mem.alloc(SOURCE_TEXTURE_SIZE);
        let vt = make_texture_vtable(e);
        e.mem.set_u32(tex, vt);
        let file = make_counted_obj(e, 1);
        e.mem.set_u32(tex + 0x44, file);
        let renderer = e.mem.alloc(0x10);
        let rvt = e.mem.alloc(0x150);
        e.mem.set_u32(rvt + 0x13c, FAKE_RENDERER_CREATE);
        e.mem.set_u32(renderer, rvt);
        match c.word(0) {
            0 => {}
            1 => {
                e.mem.set_u32(RENDERER_INSTANCE, renderer);
                e.mem.set_u32(tex + 0x24, 0x1234);
            }
            2 => {
                e.mem.set_u32(RENDERER_INSTANCE, renderer);
                e.register(FAKE_RENDERER_CREATE, |_, _| 0u32.into_ret());
            }
            3 => {
                e.mem.set_u32(RENDERER_INSTANCE, renderer);
                e.mem.set_u8(CALL_AFTER_CREATE, 1);
                e.mem.set_u8(tex + 0x40, 1);
                e.register(FAKE_RENDERER_CREATE, |e, a| {
                    e.mem.set_u32(a[1] + 0x24, 0x2345);
                    1u32.into_ret()
                });
            }
            _ => {
                e.mem.set_u32(RENDERER_INSTANCE, renderer);
                e.mem.set_u8(CALL_AFTER_CREATE, 0);
            }
        }
        vec![tex]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a5_fa50,
        source_texture::preload_locked(Ptr<NiSourceTexture>, u32)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_world(e);
        e.mem.set_u8(LOAD_AT_ONCE, c.word(0) as u8);
        let tex = e.mem.alloc(SOURCE_TEXTURE_SIZE);
        let vt = make_texture_vtable(e);
        e.mem.set_u32(tex, vt);
        vec![tex, 0]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_0090,
        source_texture::upgrade(Ptr<NiSourceTexture>)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[FILE_GET_FILE])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        setup_world(e);
        let tex = e.mem.alloc(SOURCE_TEXTURE_SIZE);
        let vt = make_texture_vtable(e);
        e.mem.set_u32(tex, vt);
        e.mem.set_u32(tex + 0x30, EMPTY_HANDLE);
        if c.word(0) != 0 {
            let rd_vt = e.mem.alloc(0xa0);
            e.mem.set_u32(rd_vt + 0x8c, FAKE_UPGRADE);
            let rd = e.mem.alloc(0x60);
            e.mem.set_u32(rd, rd_vt);
            e.mem.set_u8(
                rd + 0x5b,
                match c.word(0) {
                    1 => 1,
                    2 => 2,
                    _ => 3,
                },
            );
            e.mem.set_u32(tex + 0x24, rd);
        }
        if c.word(0) == 3 || c.word(0) == 4 {
            let f = make_counted_obj(e, 1);
            e.register_double(FILE_GET_FILE, move |_, _| f.into_ret());
        }
        vec![tex]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_0100,
        source_texture::degrade(Ptr<NiSourceTexture>)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_world(e);
        let tex = e.mem.alloc(SOURCE_TEXTURE_SIZE);
        if c.word(0) != 0 {
            let rd_vt = e.mem.alloc(0xa0);
            e.mem.set_u32(rd_vt + 0x90, FAKE_DEGRADE);
            let rd = e.mem.alloc(0x60);
            e.mem.set_u32(rd, rd_vt);
            e.mem.set_u8(rd + 0x5b, if c.word(0) == 2 { 4 } else { 3 });
            e.mem.set_u32(tex + 0x24, rd);
        }
        vec![tex]
    })
    .run()
    .assert_same();
}

#[test]
fn source_texture_construct_destruct_create_and_filename() {
    Diff::new(entry!(
        0x00a5_fc10,
        source_texture::construct(Ptr<NiSourceTexture>) -> Ptr<NiSourceTexture>
    ))
    .family(&NIMAIN)
    .goes_by_address(&[TEXTURE_LIST_ADD])
    .control_words(&[MAIN_THREAD])
    .setup(|e, _| {
        setup_world(e);
        vec![e.mem.alloc(SOURCE_TEXTURE_SIZE)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a5_fca0,
        source_texture::destruct(Ptr<NiSourceTexture>)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_TEXTURE_DESTRUCTOR, NI_FREE])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_world(e);
        let tex = e.mem.alloc(SOURCE_TEXTURE_SIZE);
        e.mem.set_u32(tex + 0x30, EMPTY_HANDLE);
        e.mem.set_u32(tex + 0x34, EMPTY_HANDLE);
        if c.word(0) == 1 {
            let pd = make_counted_obj(e, 1);
            let pr = make_counted_obj(e, 2);
            let rd = make_counted_obj(e, 1);
            let h1 = make_handle(e, 2, b"a.dds");
            let h2 = make_handle(e, 2, b"b.dds");
            e.mem.set_u32(tex + 0x24, rd);
            e.mem.set_u32(tex + 0x30, h1);
            e.mem.set_u32(tex + 0x34, h2);
            e.mem.set_u32(tex + 0x38, pr);
            e.mem.set_u32(tex + 0x3c, pd);
        }
        e.mem.set_u32(tex + 8, EMPTY_HANDLE);
        vec![tex]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_0160,
        source_texture::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_TEXTURE_DESTRUCTOR, NI_FREE, NI_SIZED_DELETE])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_world(e);
        let tex = e.mem.alloc(SOURCE_TEXTURE_SIZE);
        e.mem.set_u32(tex + 0x30, EMPTY_HANDLE);
        e.mem.set_u32(tex + 0x34, EMPTY_HANDLE);
        e.mem.set_u32(tex + 8, EMPTY_HANDLE);
        vec![tex, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_0070,
        source_texture::create_object() -> Ptr<NiSourceTexture>
    ))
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
        0x00a5_fba0,
        source_texture::set_filename(Ptr<NiSourceTexture>, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[
        STANDARDIZE_FILE_PATH,
        FILENAME_CONSTRUCT,
        FILENAME_JOIN,
        STRCPY_S,
    ])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_world(e);
        let tex = e.mem.alloc(SOURCE_TEXTURE_SIZE);
        let old = make_handle(e, 2, b"old.dds");
        let new_h = if c.word(0) == 1 {
            make_handle(e, 1, b"new.dds")
        } else {
            old
        };
        e.mem.set_u32(tex + 0x30, old);
        e.mem.set_u32(tex + 0x34, EMPTY_HANDLE);
        let name_slot = e.mem.alloc(4);
        e.mem.set_u32(name_slot, new_h);
        vec![tex, name_slot]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a5_fd70,
        source_texture::create(Ptr, Ptr, u32, u32) -> Ptr<NiSourceTexture>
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
        if c.word(0) == 2 {
            e.register(FAKE_LOAD_PIXELS, |_, _| 0u32.into_ret());
        }
        let h = make_handle(e, 1, b"tex.dds");
        let name_slot = e.mem.alloc(4);
        e.mem.set_u32(name_slot, h);
        let prefs = e.mem.alloc(12);
        e.mem.set_u32(prefs, 1);
        e.mem.set_u32(prefs + 4, 2);
        e.mem.set_u32(prefs + 8, 3);
        vec![name_slot, prefs, 0x101, 0x200]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a5_ff10,
        source_texture::create_from_pixel_data(Ptr, Ptr, Ptr) -> Ptr<NiSourceTexture>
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
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, c| {
        setup_world(e);
        let pd = if c.word(0) == 1 {
            make_counted_obj(e, 1)
        } else {
            0
        };
        let name = if c.word(1) == 1 {
            let p = e.mem.alloc(16);
            e.mem.set_cstr(p, b"img.dds");
            p
        } else {
            0
        };
        let prefs = e.mem.alloc(12);
        e.mem.set_u32(prefs, 4);
        e.mem.set_u32(prefs + 4, 5);
        e.mem.set_u32(prefs + 8, 6);
        vec![pd, name, prefs]
    })
    .run()
    .assert_same();
}

#[test]
fn source_texture_load_pixel_data_stream_and_viewer() {
    Diff::new(entry!(
        0x00a5_ffe0,
        source_texture::load_pixel_data_from_file(Ptr<NiSourceTexture>)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[HAVOK_REF_ASSIGN])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        setup_world(e);
        let conv_vt = e.mem.alloc(0x20);
        e.mem.set_u32(conv_vt + 0x0c, FAKE_CONVERTER_READ);
        let conv = e.mem.alloc(0x10);
        e.mem.set_u32(conv, conv_vt);
        e.mem.set_u32(IMAGE_CONVERTER_SLOT, conv);
        let tex = e.mem.alloc(SOURCE_TEXTURE_SIZE);
        let name_h = make_handle(e, 1, b"pic.dds");
        e.mem.set_u32(
            tex + 0x30,
            if c.word(0) == 0 { EMPTY_HANDLE } else { name_h },
        );
        e.mem.set_u32(tex + 0x34, name_h);
        if c.word(0) == 1 {
            e.mem.set_u32(tex + 0x3c, 0x9000);
        }
        if c.word(0) == 3 {
            let loaded = make_counted_obj(e, 1);
            e.register_double(FAKE_CONVERTER_READ, move |_, _| loaded.into_ret());
        }
        vec![tex]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a5_f9a0,
        source_texture::link_object(Ptr<NiSourceTexture>, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[BASE_LINK_OBJECT, POINTER_ASSIGN])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_world(e);
        let tex = e.mem.alloc(SOURCE_TEXTURE_SIZE);
        let old_pd = make_counted_obj(e, 1);
        let old_pr = make_counted_obj(e, 1);
        e.mem.set_u32(tex + 0x38, old_pr);
        e.mem.set_u32(tex + 0x3c, old_pd);
        e.mem.set_u8(tex + 0x42, u8::from(c.word(0) == 2));
        let count = u32::from(c.word(0) != 0);
        e.register_double(STREAM_GET_COUNT, move |_, _| count.into_ret());
        let linked = make_counted_obj(e, 1);
        e.register_double(STREAM_GET_OBJECT, move |_, _| linked.into_ret());
        let stream = make_stream(e, 0x1402_0004, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        vec![tex, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a5_fa90,
        source_texture::register_streamables(Ptr<NiSourceTexture>, Ptr) -> u8
    ))
    .family(&NIMAIN)
    .goes_by_address(&[BASE_REGISTER_STREAMABLES])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        setup_world(e);
        let tex = e.mem.alloc(SOURCE_TEXTURE_SIZE);
        let stream = make_stream(e, 0x1402_0004, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        match c.word(0) {
            0 => e.register(BASE_REGISTER_STREAMABLES, |_, _| 0u32.into_ret()),
            1 => {}
            2 => {
                let pr = make_counted_obj(e, 1);
                e.mem.set_u32(tex + 0x38, pr);
            }
            _ => {
                let pd = make_counted_obj(e, 1);
                e.mem.set_u32(tex + 0x3c, pd);
            }
        }
        vec![tex, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a5_fae0,
        source_texture::is_equal(Ptr<NiSourceTexture>, Ptr<NiSourceTexture>) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[BASE_IS_EQUAL])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, c| {
        setup_world(e);
        let a = e.mem.alloc(SOURCE_TEXTURE_SIZE);
        let b = e.mem.alloc(SOURCE_TEXTURE_SIZE);
        let pd = make_counted_obj(e, 1);
        e.mem.set_u32(a + 0x30, EMPTY_HANDLE);
        e.mem.set_u32(b + 0x30, EMPTY_HANDLE);
        match c.word(0) {
            0 => {}
            1 => e.register(BASE_IS_EQUAL, |_, _| 0u32.into_ret()),
            2 => e.mem.set_u32(b + 0x30, 0x1234),
            3 => e.mem.set_u32(a + 0x3c, pd),
            4 => {
                e.mem.set_u32(a + 0x3c, pd);
                e.mem.set_u32(b + 0x3c, pd);
            }
            _ => e.mem.set_u8(b + 0x42, 1),
        }
        vec![a, b]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_0180,
        source_texture::load_binary(Ptr<NiSourceTexture>, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[
        BASE_LOAD_BINARY,
        FILE_ACCESS,
        FIXED_STRING_ASSIGN,
        FILENAME_CONSTRUCT,
        FILENAME_JOIN,
        STRCPY_S,
    ])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, c| {
        setup_world(e);
        let tex = make_counted_obj(e, 2);
        e.mem.set_u32(tex + 0x30, EMPTY_HANDLE);
        e.mem.set_u32(tex + 0x34, EMPTY_HANDLE);
        let (ver, ext_byte, layout_val): (u32, u8, u32) = match c.word(0) {
            0 => (0x0303_000b, 1, 4),
            1 => (0x0500_0000, 0, 5),
            2 => (0x1401_0000, 1, 6),
            3 => (0x1402_0004, 1, 6),
            4 => (0x1402_0004, 0, 6),
            _ => (0x1402_0004, 0, 6),
        };
        let step = Rc::new(Cell::new(0u32));
        e.register_double(FAKE_READ, move |e, a| {
            let n = step.get();
            step.set(n + 1);
            if a[2] == 1 {
                let b = if n == 0 { ext_byte } else { 1 };
                e.mem.set_u8(a[1], b);
            } else if a[2] == 4 {
                e.mem.set_u32(a[1], layout_val);
            }
            a[2].into_ret()
        });
        let stream = make_stream(e, ver, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        let svt = e.mem.u32(stream);
        e.mem.set_u32(svt + 0x28, FAKE_STREAM_FOUND);
        if c.word(0) == 2 || c.word(0) == 3 {
            let tries = Rc::new(Cell::new(0u32));
            e.register_double(STREAM_NEXT_PATH, move |e, a| {
                let t = tries.get();
                tries.set(t + 1);
                if t == 0 || t == 2 {
                    e.mem.set_cstr(a[1], b"cand.dds");
                    1u32.into_ret()
                } else {
                    0u32.into_ret()
                }
            });
            if c.word(0) == 2 {
                let found_tex = make_counted_obj(e, 2);
                e.register_double(STREAM_GET_TEXTURE, move |e, a| {
                    e.mem.set_u32(a[2], found_tex);
                    Ret::default()
                });
            } else {
                e.register(FILE_ACCESS, |_, _| 1u32.into_ret());
            }
        } else if c.word(0) == 4 || c.word(0) == 5 {
            let h = make_handle(e, 2, b"int.dds");
            e.mem.set_u32(tex + 0x34, h);
            if c.word(0) == 5 {
                let found_tex = make_counted_obj(e, 2);
                e.register_double(STREAM_GET_TEXTURE, move |e, a| {
                    e.mem.set_u32(a[2], found_tex);
                    Ret::default()
                });
            }
        }
        vec![tex, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_0600,
        source_texture::save_binary(Ptr<NiSourceTexture>, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[BASE_SAVE_BINARY])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_world(e);
        let tex = e.mem.alloc(SOURCE_TEXTURE_SIZE);
        e.mem.set_u8(tex + 0x42, c.word(0) as u8);
        e.mem.set_u32(tex + 0x38, 0x1111);
        e.mem.set_u32(tex + 0x3c, 0x2222);
        let stream = make_stream(e, 0x1402_0004, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        vec![tex, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_0770,
        source_texture::get_viewer_strings(Ptr<NiSourceTexture>, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC, ARRAY_SET_AT])
    .control_words(&[MAIN_THREAD])
    .setup(|e, _| {
        setup_world(e);
        let tex = e.mem.alloc(SOURCE_TEXTURE_SIZE);
        let h = make_handle(e, 1, b"diffuse.dds");
        e.mem.set_u32(tex + 0x34, h);
        let strings = make_viewer_strings(e, 2, 4);
        vec![tex, strings]
    })
    .run()
    .assert_same();
}
