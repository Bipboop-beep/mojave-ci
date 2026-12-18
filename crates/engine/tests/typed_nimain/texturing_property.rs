//! Differential tests for `NiTexturingProperty` (`gamebryo-036`, 42 functions).

use super::math_world::{
    all_viewer_doubles, make_stream, make_viewer_strings, object_world, register_stream_doubles,
    ROUNDING_BY_THREAD,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{texturing_property, NIMAIN};
use std::cell::Cell;
use std::rc::Rc;

const TEXTURING_PROPERTY_RTTI: u32 = 0x011f_49a4;
const DEFAULT_PROPERTY_SLOT: u32 = 0x011f_49ac;
const TEXTURING_PROPERTY_SIZE: u32 = 0x30;
const EMPTY_FIXED_STRING: u32 = 0x0109_b220;
const EMPTY_HANDLE: u32 = 0x5151_0100;
const ZERO_POINT_2: u32 = 0x011f_4980;
const TRANSFORM_CENTRE: u32 = 0x0101_6248;
const LOAD_AT_ONCE: u32 = 0x011a_9594;
const PLATFORM_DIRECTORY: u32 = 0x011f_4a78;
const SIGNALLING_NAN: u32 = 0x7f80_0001;

const MAP_VTABLE: u32 = 0x0109_c4c4;
const SLOT_5_MAP_VTABLE: u32 = 0x0109_c4d8;
const SHADER_MAP_VTABLE: u32 = 0x0109_c4ec;
const SLOT_7_MAP_VTABLE: u32 = 0x0109_c500;

const ARRAY_ADD: u32 = 0x0096_a610;
const ARRAY_SET_AT: u32 = 0x0096_ae90;
const BASE_LINK_OBJECT: u32 = 0x00a4_7360;
const STANDARDIZE_FILE_PATH: u32 = 0x00a5_7500;
const GET_FIXED_STRING: u32 = 0x00a5_b690;
const OBJECT_NET_COPY_MEMBERS: u32 = 0x00a5_d7a0;
const BASE_SAVE_BINARY: u32 = 0x00a5_d7b0;
const TEXTURE_LIST_ADD: u32 = 0x00a5_f7b0;
const BASE_REGISTER_STREAMABLES: u32 = 0x00a6_2130;
const BASE_IS_EQUAL: u32 = 0x00a6_2140;
const STREAM_GET_OBJECT: u32 = 0x00a6_3430;
const STREAM_GET_COUNT: u32 = 0x00a6_3460;
const STREAM_SET_COUNT: u32 = 0x00a6_4700;
const TRANSFORM_DIFFERS: u32 = 0x00a8_8c60;
const TRANSFORM_CONSTRUCT: u32 = 0x00a8_8eb0;
const TRANSFORM_LOAD: u32 = 0x00a8_8f00;
const TRANSFORM_SAVE: u32 = 0x00a8_8f80;
const NI_ALLOC: u32 = 0x00aa_1070;
const NI_FREE: u32 = 0x00aa_10f0;
const NI_STRICMP: u32 = 0x00aa_1360;
const NI_NEW: u32 = 0x00aa_13e0;
const NI_SIZED_DELETE: u32 = 0x00aa_1460;
const FILENAME_CONSTRUCT: u32 = 0x00aa_27d0;
const FILENAME_JOIN: u32 = 0x00aa_29d0;
const MEMORY_ALLOC: u32 = 0x00aa_3e40;
const MEMORY_FREE: u32 = 0x00aa_4060;
const CLONE_MAP_SET: u32 = 0x00b5_7ea0;
const STRCPY_S: u32 = 0x00ec_65a6;

const FAKE_DELETE_0: u32 = 0x00ff_7400;
const FAKE_DELETE_THIS: u32 = 0x00ff_7404;
const FAKE_MAP_LOAD: u32 = 0x00ff_7408;
const FAKE_MAP_SAVE: u32 = 0x00ff_740c;
const FAKE_TEX_REG: u32 = 0x00ff_7410;
const FAKE_TEX_EQ: u32 = 0x00ff_7414;
const FAKE_READ: u32 = 0x00ff_7418;
const FAKE_WRITE: u32 = 0x00ff_741c;
const FAKE_SAVE_LINK: u32 = 0x00ff_7420;

fn make_counted(e: &mut Engine, refs: u32) -> u32 {
    let vt = e.mem.alloc(0x64);
    e.mem.set_u32(vt, FAKE_DELETE_0);
    e.mem.set_u32(vt + 0x04, FAKE_DELETE_THIS);
    e.mem.set_u32(vt + 0x54, FAKE_TEX_REG);
    e.mem.set_u32(vt + 0x5c, FAKE_TEX_EQ);
    let obj = e.mem.alloc(0x20);
    e.mem.set_u32(obj, vt);
    e.mem.set_u32(obj + 4, refs);
    obj
}

fn make_map(e: &mut Engine, size: u32, vtable: u32, flags: u16, tex: u32, xform: u32) -> u32 {
    let m = e.mem.alloc(size);
    e.mem.set_u32(m, vtable);
    e.mem.set_u16(m + 4, flags);
    e.mem.set_u32(m + 8, tex);
    e.mem.set_u32(m + 0x0c, xform);
    m
}

fn make_prop_with_maps(e: &mut Engine, maps: &[u32], shader_maps: Option<&[u32]>) -> u32 {
    let prop = e.mem.alloc(TEXTURING_PROPERTY_SIZE);
    let cap = (maps.len().max(9)) as u16;
    let elems = e.mem.alloc(u32::from(cap) * 4);
    let mut used = 0u16;
    for (i, &m) in maps.iter().enumerate() {
        e.mem.set_u32(elems + 4 * i as u32, m);
        if m != 0 {
            used += 1;
        }
    }
    e.mem.set_u32(prop + 0x20, elems);
    e.mem.set_u16(prop + 0x24, cap);
    e.mem.set_u16(prop + 0x26, maps.len() as u16);
    e.mem.set_u16(prop + 0x28, used);
    e.mem.set_u16(prop + 0x2a, 1);
    if let Some(smaps) = shader_maps {
        let svt = e.mem.alloc(8);
        e.mem.set_u32(svt, FAKE_DELETE_0);
        let arr = e.mem.alloc(0x10);
        let scap = smaps.len().max(1) as u16;
        let selems = e.mem.alloc(u32::from(scap) * 4);
        let mut sused = 0u16;
        for (i, &m) in smaps.iter().enumerate() {
            e.mem.set_u32(selems + 4 * i as u32, m);
            if m != 0 {
                sused += 1;
            }
        }
        e.mem.set_u32(arr, svt);
        e.mem.set_u32(arr + 4, selems);
        e.mem.set_u16(arr + 8, scap);
        e.mem.set_u16(arr + 0x0a, smaps.len() as u16);
        e.mem.set_u16(arr + 0x0c, sused);
        e.mem.set_u16(arr + 0x0e, 1);
        e.mem.set_u32(prop + 0x2c, arr);
    }
    prop
}

fn setup_world(e: &mut Engine) {
    object_world(e);
    all_viewer_doubles(e);
    register_stream_doubles(e);
    e.map(0x0108_0000, 0x1000);
    e.map(0x011a_9000, 0x1000);
    e.mem.set_u32(EMPTY_FIXED_STRING, EMPTY_HANDLE);
    e.mem.set_cstr(EMPTY_HANDLE, b"");
    e.mem.set_cstr(0x5151_0270, b"NiTexturingProperty");
    e.mem.set_u32(TEXTURING_PROPERTY_RTTI, 0x5151_0270);
    e.mem.set_f32(ZERO_POINT_2, 0.0);
    e.mem.set_f32(ZERO_POINT_2 + 4, 0.0);
    e.mem.set_f32(TRANSFORM_CENTRE, 0.5);
    e.mem.set_u8(LOAD_AT_ONCE, 0);
    e.mem.set_u32(PLATFORM_DIRECTORY, 0);

    // Map vtables for Map / BumpMap / ShaderMap / ParallaxMap so vcall(+0/+4/+8) works.
    for vt in [
        MAP_VTABLE,
        SLOT_5_MAP_VTABLE,
        SHADER_MAP_VTABLE,
        SLOT_7_MAP_VTABLE,
    ] {
        e.mem.set_u32(vt, FAKE_DELETE_0);
        e.mem.set_u32(vt + 4, FAKE_MAP_LOAD);
        e.mem.set_u32(vt + 8, FAKE_MAP_SAVE);
    }

    // Working SetAt (0096ae90) that updates size/base/elements so constructor/decal loops work.
    e.register(ARRAY_SET_AT, |e, a| {
        let arr = a[0];
        let idx = a[1];
        let val = e.mem.u32(a[2]);
        let base = e.mem.u32(arr + 4);
        if base != 0 {
            e.mem.set_u32(base + 4 * idx, val);
        }
        let sz = e.mem.u16(arr + 0x0a);
        if idx >= u32::from(sz) {
            e.mem.set_u16(arr + 0x0a, (idx + 1) as u16);
        }
        Ret::default()
    });
    e.register(NI_NEW, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register(NI_FREE, |_, _| Ret::default());
    e.register(NI_SIZED_DELETE, |_, _| Ret::default());
    e.register(MEMORY_ALLOC, |e, a| e.mem.alloc(a[1].max(1)).into_ret());
    e.register(MEMORY_FREE, |_, _| Ret::default());
    e.register(OBJECT_NET_COPY_MEMBERS, |_, _| Ret::default());
    e.register(CLONE_MAP_SET, |_, _| Ret::default());
    e.register(TEXTURE_LIST_ADD, |_, _| Ret::default());
    e.register(STANDARDIZE_FILE_PATH, |_, _| Ret::default());
    e.register(FILENAME_CONSTRUCT, |_, a| a[0].into_ret());
    e.register(FILENAME_JOIN, |_, _| Ret::default());
    e.register(BASE_LINK_OBJECT, |_, _| Ret::default());
    e.register(BASE_SAVE_BINARY, |_, _| Ret::default());
    e.register(BASE_REGISTER_STREAMABLES, |_, _| 1u32.into_ret());
    e.register(BASE_IS_EQUAL, |_, _| 1u32.into_ret());
    e.register(STREAM_GET_COUNT, |_, _| 0u32.into_ret());
    e.register(STREAM_GET_OBJECT, |_, _| 0u32.into_ret());
    e.register(STREAM_SET_COUNT, |_, _| Ret::default());
    e.register(GET_FIXED_STRING, |e, a| {
        if a[0] == 0 {
            EMPTY_HANDLE.into_ret()
        } else {
            let b = e.mem.alloc(0x10);
            e.mem.set_u32(b, 1);
            (b + 8).into_ret()
        }
    });
    e.register(NI_STRICMP, |e, a| {
        let s1 = e.mem.cstr(a[0]);
        let s2 = e.mem.cstr(a[1]);
        u32::from(!s1.eq_ignore_ascii_case(&s2)).into_ret()
    });
    e.register(TRANSFORM_DIFFERS, |_, _| 0u32.into_ret());
    e.register(TRANSFORM_CONSTRUCT, |_, a| a[0].into_ret());
    e.register(TRANSFORM_LOAD, |_, _| Ret::default());
    e.register(TRANSFORM_SAVE, |_, _| Ret::default());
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
    e.register(FAKE_MAP_LOAD, |_, _| Ret::default());
    e.register(FAKE_MAP_SAVE, |_, _| Ret::default());
    e.register(FAKE_TEX_REG, |_, _| 1u32.into_ret());
    e.register(FAKE_TEX_EQ, |_, _| 1u32.into_ret());
    e.register(FAKE_READ, |_, a| a[2].into_ret());
    e.register(FAKE_WRITE, |_, a| a[2].into_ret());
    e.register(FAKE_SAVE_LINK, |_, _| Ret::default());
}

#[test]
fn texturing_property_small_helpers_and_rtti() {
    Diff::new(entry!(
        0x00a6_a000,
        texturing_property::property_type(Ptr) -> u32
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .setup(|_, _| vec![0x1000])
    .run()
    .assert_same();

    Diff::new(entry!(0x00a6_a140, texturing_property::get_rtti() -> Ptr))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a6_9b00,
        texturing_property::texture_transform_default(Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_world(e);
        if c.word(0) == 1 {
            e.mem.set_u32(TRANSFORM_CENTRE, SIGNALLING_NAN);
        }
        vec![e.mem.alloc(0x48)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_9b40,
        texturing_property::update_multitexture_flag(Ptr, u32)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_world(e);
        let prop = match c.word(0) {
            0 => make_prop_with_maps(e, &[0x1111, 0, 0], None),
            1 => make_prop_with_maps(e, &[0, 0x2222, 0], None),
            _ => make_prop_with_maps(e, &[0, 0], None),
        };
        vec![prop, if c.word(0) == 2 { 0x3333 } else { 0 }]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_9b90,
        texturing_property::viewer_string_clamp_mode(u32, u32) -> u32
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        setup_world(e);
        let label = e.mem.alloc(16);
        e.mem.set_cstr(label, b"Clamp");
        vec![label, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_9c50,
        texturing_property::viewer_string_filter_mode(u32, u32) -> u32
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8])])
    .setup(|e, c| {
        setup_world(e);
        let label = e.mem.alloc(16);
        e.mem.set_cstr(label, b"Filter");
        vec![label, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_9d80,
        texturing_property::find_map_index_from_name(u32, u32) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_STRICMP])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_world(e);
        let k0 = e.mem.alloc(16);
        e.mem.set_cstr(k0, b"base");
        let k3 = e.mem.alloc(16);
        e.mem.set_cstr(k3, b"glow");
        e.mem.set_u32(0x011f_49b0, k0);
        e.mem.set_u32(0x011f_49bc, k3);
        let text_slot = e.mem.alloc(4);
        let out_idx = e.mem.alloc(4);
        match c.word(0) {
            0 => e.mem.set_u32(text_slot, k0),
            1 => {
                let w = e.mem.alloc(16);
                e.mem.set_cstr(w, b"GLOW");
                e.mem.set_u32(text_slot, w);
            }
            _ => {
                let w = e.mem.alloc(16);
                e.mem.set_cstr(w, b"missing");
                e.mem.set_u32(text_slot, w);
            }
        }
        vec![text_slot, out_idx]
    })
    .run()
    .assert_same();
}

#[test]
fn texturing_property_map_constructors_destructors_and_equality() {
    Diff::new(entry!(
        0x00a6_9dd0,
        texturing_property::map_construct_default(Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .setup(|e, _| {
        setup_world(e);
        vec![e.mem.alloc(0x10)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_9e00,
        texturing_property::map_construct(Ptr, u32, u32, u32, u32, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_world(e);
        let tex = if c.word(0) == 1 {
            make_counted(e, 1)
        } else {
            0
        };
        vec![e.mem.alloc(0x10), tex, 2, 3, 1, 0x5000]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_9fb0,
        texturing_property::bump_map_construct_default(Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .control_words(ROUNDING_BY_THREAD)
    .setup(|e, _| {
        setup_world(e);
        vec![e.mem.alloc(0x28)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_a010,
        texturing_property::parallax_map_construct_default(Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .control_words(ROUNDING_BY_THREAD)
    .setup(|e, _| {
        setup_world(e);
        vec![e.mem.alloc(0x14)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_a8b0,
        texturing_property::map_copy_construct(Ptr, Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[TRANSFORM_CONSTRUCT])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_world(e);
        let tex = make_counted(e, 1);
        let xform = if c.word(0) != 0 {
            let x = e.mem.alloc(0x48);
            e.mem.set_u32(x + 8, SIGNALLING_NAN);
            e.mem.set_u32(x + 0x44, 2);
            x
        } else {
            0
        };
        if c.word(0) == 2 {
            e.register(MEMORY_ALLOC, |_, _| 0u32.into_ret());
        }
        let src = make_map(e, 0x10, MAP_VTABLE, 0x3102, tex, xform);
        vec![e.mem.alloc(0x10), src]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_a9f0,
        texturing_property::map_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, c| {
        setup_world(e);
        let tex = if c.word(0) == 1 {
            make_counted(e, 1)
        } else {
            0
        };
        let m = make_map(e, 0x10, MAP_VTABLE, 0, tex, 0x8000);
        vec![m, c.word(1)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_9e60,
        texturing_property::map_is_equal(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[TRANSFORM_DIFFERS])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, c| {
        setup_world(e);
        let t1 = make_counted(e, 1);
        let x1 = e.mem.alloc(0x48);
        let x2 = e.mem.alloc(0x48);
        let (a, b) = match c.word(0) {
            0 => (
                make_map(e, 0x10, MAP_VTABLE, 0x3100, 0, 0),
                make_map(e, 0x10, MAP_VTABLE, 0x3100, 0, 0),
            ),
            1 => (
                make_map(e, 0x10, MAP_VTABLE, 0x3100, 0, 0),
                make_map(e, 0x10, MAP_VTABLE, 0x3100, t1, 0),
            ),
            2 => {
                e.register(FAKE_TEX_EQ, |_, _| 0u32.into_ret());
                (
                    make_map(e, 0x10, MAP_VTABLE, 0x3100, t1, 0),
                    make_map(e, 0x10, MAP_VTABLE, 0x3100, t1, 0),
                )
            }
            3 => (
                make_map(e, 0x10, MAP_VTABLE, 0x3100, t1, 0),
                make_map(e, 0x10, MAP_VTABLE, 0x3101, t1, 0),
            ),
            4 => (
                make_map(e, 0x10, MAP_VTABLE, 0x3100, t1, x1),
                make_map(e, 0x10, MAP_VTABLE, 0x3100, t1, 0),
            ),
            _ => {
                e.register(TRANSFORM_DIFFERS, |_, _| 1u32.into_ret());
                (
                    make_map(e, 0x10, MAP_VTABLE, 0x3100, t1, x1),
                    make_map(e, 0x10, MAP_VTABLE, 0x3100, t1, x2),
                )
            }
        };
        vec![a, b]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_9ed0,
        texturing_property::bump_map_is_equal(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[TRANSFORM_DIFFERS])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_world(e);
        let a = make_map(e, 0x28, SLOT_5_MAP_VTABLE, 0x3100, 0, 0);
        let b = make_map(e, 0x28, SLOT_5_MAP_VTABLE, 0x3100, 0, 0);
        if c.word(0) == 1 {
            e.mem.set_f32(b + 0x20, 1.5);
        } else if c.word(0) == 2 {
            e.mem.set_u32(a + 0x10, 0x7fc0_0001);
            e.mem.set_u32(b + 0x10, 0x7fc0_0001);
        }
        vec![a, b]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_9f50,
        texturing_property::shader_map_is_equal(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[TRANSFORM_DIFFERS])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_world(e);
        let a = make_map(e, 0x14, SHADER_MAP_VTABLE, 0x3100, 0, 0);
        let b = make_map(e, 0x14, SHADER_MAP_VTABLE, 0x3100, 0, 0);
        e.mem.set_u32(a + 0x10, 7);
        e.mem.set_u32(b + 0x10, if c.word(0) == 1 { 7 } else { 8 });
        vec![a, b]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_9f80,
        texturing_property::parallax_map_is_equal(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[TRANSFORM_DIFFERS])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_world(e);
        let a = make_map(e, 0x14, SLOT_7_MAP_VTABLE, 0x3100, 0, 0);
        let b = make_map(e, 0x14, SLOT_7_MAP_VTABLE, 0x3100, 0, 0);
        e.mem.set_f32(a + 0x10, 0.5);
        match c.word(0) {
            0 => e.mem.set_f32(b + 0x10, 0.5),
            1 => e.mem.set_f32(b + 0x10, 0.25),
            _ => {
                e.mem.set_u32(a + 0x10, 0x7fc0_0001);
                e.mem.set_u32(b + 0x10, 0x7fc0_0001);
            }
        }
        vec![a, b]
    })
    .run()
    .assert_same();
}

#[test]
fn texturing_property_arrays_lifecycle_sdm_and_clone() {
    Diff::new(entry!(
        0x00a6_a050,
        texturing_property::map_array_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_FREE])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_world(e);
        let arr = e.mem.alloc(0x10);
        let block = e.mem.alloc(16);
        e.mem.set_u32(arr + 4, block);
        vec![arr, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_a080,
        texturing_property::shader_map_array_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_FREE])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_world(e);
        let arr = e.mem.alloc(0x10);
        let block = e.mem.alloc(16);
        e.mem.set_u32(arr + 4, block);
        vec![arr, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_a990,
        texturing_property::shader_map_array_construct(Ptr, u32, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 3])])
    .setup(|e, c| {
        setup_world(e);
        vec![e.mem.alloc(0x10), c.word(0), 2]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a6_aa40, texturing_property::construct(Ptr) -> Ptr))
        .family(&NIMAIN)
        .goes_by_address(&[NI_ALLOC, ARRAY_SET_AT])
        .control_words(&[MAIN_THREAD])
        .setup(|e, _| {
            setup_world(e);
            vec![e.mem.alloc(TEXTURING_PROPERTY_SIZE)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a6_abb0,
        texturing_property::construct_from_file(Ptr, u32, Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[
        NI_ALLOC,
        NI_NEW,
        ARRAY_SET_AT,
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
        let name = e.mem.alloc(16);
        e.mem.set_cstr(name, b"tex.dds");
        let name_ptr = e.mem.alloc(4);
        e.mem.set_u32(name_ptr, name);
        let prefs = e.mem.alloc(12);
        if c.word(0) == 0 {
            e.register(MEMORY_ALLOC, |_, _| 0u32.into_ret());
        }
        vec![e.mem.alloc(TEXTURING_PROPERTY_SIZE), 0, name_ptr, prefs]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_ad40,
        texturing_property::create_object() -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_NEW, NI_ALLOC, ARRAY_SET_AT])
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

    Diff::new(entry!(0x00a6_a0b0, texturing_property::destruct(Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[NI_FREE])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            setup_world(e);
            let m0 = make_map(e, 0x10, MAP_VTABLE, 0, 0, 0);
            let s0 = make_map(e, 0x14, SHADER_MAP_VTABLE, 0, 0, 0);
            let prop = if c.word(0) == 1 {
                make_prop_with_maps(e, &[m0, 0], Some(&[s0, 0]))
            } else {
                make_prop_with_maps(e, &[], None)
            };
            e.mem.set_u32(prop + 8, EMPTY_HANDLE);
            vec![prop]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a6_ab90,
        texturing_property::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_FREE, NI_SIZED_DELETE])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_world(e);
        let prop = make_prop_with_maps(e, &[], None);
        e.mem.set_u32(prop + 8, EMPTY_HANDLE);
        vec![prop, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a6_b410, texturing_property::sdm_init()))
        .family(&NIMAIN)
        .goes_by_address(&[NI_NEW, NI_ALLOC, ARRAY_SET_AT])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            setup_world(e);
            for slot in (0x011f_49b0..=0x011f_49d4).step_by(4) {
                e.mem.set_u32(slot, EMPTY_HANDLE);
            }
            e.mem.set_u32(0x011f_49bc, 0x0109_c5dc);
            if c.word(0) == 0 {
                e.register(NI_NEW, |_, _| 0u32.into_ret());
            }
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a6_a6f0, texturing_property::sdm_shutdown()))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            setup_world(e);
            if c.word(0) == 1 {
                let prev = make_counted(e, 1);
                e.mem.set_u32(DEFAULT_PROPERTY_SLOT, prev);
                let blk = e.mem.alloc(0x10);
                e.mem.set_u32(blk, 2);
                e.mem.set_u32(0x011f_49b0, blk + 8);
            }
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a6_bb00,
        texturing_property::copy_members(Ptr, Ptr, u32)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[
        OBJECT_NET_COPY_MEMBERS,
        ARRAY_SET_AT,
        NI_ALLOC,
        NI_FREE,
        TRANSFORM_CONSTRUCT,
    ])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Flag])
    .expect_stops(|c| c.word(0) == 0)
    .setup(|e, c| {
        setup_world(e);
        let m0 = make_map(e, 0x10, MAP_VTABLE, 0x3100, 0, 0);
        let m5 = make_map(e, 0x28, SLOT_5_MAP_VTABLE, 0x3100, 0, 0);
        e.mem.set_u32(m5 + 0x10, SIGNALLING_NAN);
        let m7 = make_map(e, 0x14, SLOT_7_MAP_VTABLE, 0x3100, 0, 0);
        e.mem.set_f32(m7 + 0x10, 0.25);
        let sm = make_map(e, 0x14, SHADER_MAP_VTABLE, 0x3100, 0, 0);
        e.mem.set_u32(sm + 0x10, 9);
        let src = make_prop_with_maps(e, &[m0, 0, 0, 0, 0, m5, 0, m7], Some(&[sm, 0]));
        let dst = make_prop_with_maps(e, &[], None);
        if c.word(0) == 0 {
            e.register(MEMORY_ALLOC, |_, _| 0u32.into_ret());
        }
        vec![src, dst, 0x77]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_c610,
        texturing_property::create_clone(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[
        NI_NEW,
        NI_ALLOC,
        NI_FREE,
        ARRAY_SET_AT,
        OBJECT_NET_COPY_MEMBERS,
        TRANSFORM_CONSTRUCT,
        CLONE_MAP_SET,
    ])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        setup_world(e);
        let m0 = make_map(e, 0x10, MAP_VTABLE, 0x3100, 0, 0);
        let src = make_prop_with_maps(e, &[m0], None);
        if c.word(0) == 1 {
            e.mem.set_u32(src + 0x0c, 0x6000);
        }
        let cloning = e.mem.alloc(0x40);
        vec![src, cloning]
    })
    .run()
    .assert_same();
}

#[test]
fn texturing_property_decal_stream_equality_and_viewer() {
    Diff::new(entry!(
        0x00a6_a150,
        texturing_property::set_decal_map(Ptr, u32, u32)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[ARRAY_SET_AT, NI_ALLOC, NI_FREE])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        setup_world(e);
        let old = make_map(e, 0x10, MAP_VTABLE, 0, 0, 0);
        let new_m = make_map(e, 0x10, MAP_VTABLE, 0, 0, 0);
        match c.word(0) {
            0 => {
                let p = make_prop_with_maps(e, &[0, 0, 0, 0, 0, 0, 0, 0, 0], None);
                vec![p, 0, new_m]
            }
            1 => {
                let p = make_prop_with_maps(e, &[0, 0, 0, 0, 0, 0, 0, 0, old], None);
                vec![p, 0, 0]
            }
            2 => {
                let p = make_prop_with_maps(e, &[0, 0, 0, 0, 0, 0, 0, 0], None);
                vec![p, 2, new_m]
            }
            _ => {
                let p = make_prop_with_maps(e, &[0, 0, 0, 0, 0, 0, 0, 0], None);
                vec![p, 0, 0]
            }
        }
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_a240,
        texturing_property::link_object(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[BASE_LINK_OBJECT, ARRAY_SET_AT, NI_ALLOC, NI_FREE])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        setup_world(e);
        let maps: Vec<u32> = (0..9)
            .map(|_| make_map(e, 0x10, MAP_VTABLE, 0, 0, 0))
            .collect();
        let sm = make_map(e, 0x14, SHADER_MAP_VTABLE, 0, 0, 0);
        let prop = make_prop_with_maps(e, &maps, Some(&[sm]));
        let ver = if c.word(0) == 0 {
            0x1402_0004
        } else {
            0x1402_0005
        };
        let seq: &'static [u32] = &[9, 1, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1];
        let idx = Rc::new(Cell::new(0usize));
        e.register_double(STREAM_GET_COUNT, move |_, _| {
            let i = idx.get();
            idx.set(i + 1);
            seq.get(i).copied().unwrap_or(0).into_ret()
        });
        let tex = make_counted(e, 2);
        e.register_double(STREAM_GET_OBJECT, move |_, _| tex.into_ret());
        let stream = make_stream(e, ver, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        vec![prop, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_a560,
        texturing_property::register_streamables(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[BASE_REGISTER_STREAMABLES])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_world(e);
        let ok = c.word(0);
        e.register_double(BASE_REGISTER_STREAMABLES, move |_, _| ok.into_ret());
        let tex = make_counted(e, 1);
        let m0 = make_map(e, 0x10, MAP_VTABLE, 0, tex, 0);
        let s0 = make_map(e, 0x14, SHADER_MAP_VTABLE, 0, tex, 0);
        let prop = make_prop_with_maps(e, &[m0, 0], Some(&[s0]));
        let stream = make_stream(e, 0x1402_0005, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        vec![prop, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_a5f0,
        texturing_property::is_equal(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[BASE_IS_EQUAL, TRANSFORM_DIFFERS])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        setup_world(e);
        let make_full = |e: &mut Engine, extra: u32| {
            let m0 = make_map(e, 0x10, MAP_VTABLE, 0x3100, 0, 0);
            let m5 = make_map(e, 0x28, SLOT_5_MAP_VTABLE, 0x3100, 0, 0);
            let m7 = make_map(e, 0x14, SLOT_7_MAP_VTABLE, 0x3100, 0, 0);
            let s0 = make_map(e, 0x14, SHADER_MAP_VTABLE, 0x3100, 0, 0);
            e.mem.set_u32(s0 + 0x10, extra);
            make_prop_with_maps(e, &[m0, 0, 0, 0, 0, m5, 0, m7], Some(&[s0]))
        };
        let a = make_full(e, 5);
        let b = match c.word(0) {
            0 => make_full(e, 5),
            1 => make_full(e, 6),
            2 => {
                let p = make_full(e, 5);
                e.mem.set_u16(p + 0x18, 9);
                p
            }
            _ => {
                e.register(BASE_IS_EQUAL, |_, _| 0u32.into_ret());
                make_full(e, 5)
            }
        };
        vec![a, b]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_ad60,
        texturing_property::load_binary(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[ARRAY_SET_AT, NI_ALLOC, NI_FREE])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_world(e);
        let (ver, words): (u32, &'static [u32]) = match c.word(0) {
            0 => (0x0303_000c, &[2, 6, 1, 0, 0, 0, 0, 1]),
            1 => (0x1401_0001, &[2, 7, 1, 0, 0, 0, 0, 1, 0, 0]),
            _ => (0x1402_0005, &[0x0004, 8, 1, 0, 0, 0, 0, 1, 0, 1, 1, 1]),
        };
        let idx = Rc::new(Cell::new(0usize));
        e.register_double(FAKE_READ, move |e, a| {
            let i = idx.get();
            idx.set(i + 1);
            let w = words.get(i).copied().unwrap_or(0);
            e.mem.write(a[1], &w.to_le_bytes()[..a[2] as usize]);
            a[2].into_ret()
        });
        let stream = make_stream(e, ver, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        let prop = make_prop_with_maps(e, &[], None);
        vec![prop, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_b250,
        texturing_property::save_binary(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[BASE_SAVE_BINARY])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_world(e);
        let m0 = make_map(e, 0x10, MAP_VTABLE, 0x3100, 0, 0);
        let s0 = make_map(e, 0x14, SHADER_MAP_VTABLE, 0x3100, 0, 0);
        let prop = if c.word(0) == 1 {
            make_prop_with_maps(e, &[m0, 0], Some(&[s0]))
        } else {
            make_prop_with_maps(e, &[m0], None)
        };
        let stream = make_stream(e, 0x1402_0005, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        vec![prop, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_b640,
        texturing_property::map_load_binary(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[TRANSFORM_LOAD])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_world(e);
        let (ver, words): (u32, &'static [u32]) = match c.word(0) {
            0 => (0x0401_000f, &[1, 2, 3, 0, 0, 0]),
            1 => (0x0a00_010a, &[2, 3, 4, 0, 0, 1]),
            _ => (0x1401_0002, &[0x3102, 1]),
        };
        let idx = Rc::new(Cell::new(0usize));
        e.register_double(FAKE_READ, move |e, a| {
            let i = idx.get();
            idx.set(i + 1);
            let w = words.get(i).copied().unwrap_or(0);
            e.mem.write(a[1], &w.to_le_bytes()[..a[2] as usize]);
            a[2].into_ret()
        });
        let stream = make_stream(e, ver, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        vec![make_map(e, 0x10, MAP_VTABLE, 0, 0, 0), stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_b830,
        texturing_property::map_save_binary(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[TRANSFORM_SAVE])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_world(e);
        let xform = if c.word(0) == 1 { e.mem.alloc(0x48) } else { 0 };
        let stream = make_stream(e, 0x1402_0005, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        vec![make_map(e, 0x10, MAP_VTABLE, 0x3101, 0x5555, xform), stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_b8c0,
        texturing_property::bump_map_load_binary(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[TRANSFORM_LOAD])
    .control_words(&[MAIN_THREAD])
    .setup(|e, _| {
        setup_world(e);
        let stream = make_stream(e, 0x1402_0005, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        vec![make_map(e, 0x28, SLOT_5_MAP_VTABLE, 0, 0, 0), stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_b9a0,
        texturing_property::bump_map_save_binary(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[TRANSFORM_SAVE])
    .control_words(&[MAIN_THREAD])
    .setup(|e, _| {
        setup_world(e);
        let stream = make_stream(e, 0x1402_0005, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        vec![make_map(e, 0x28, SLOT_5_MAP_VTABLE, 0x3100, 0, 0), stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_ba80,
        texturing_property::extra_map_load_binary(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[TRANSFORM_LOAD])
    .control_words(&[MAIN_THREAD])
    .setup(|e, _| {
        setup_world(e);
        let stream = make_stream(e, 0x1402_0005, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        vec![make_map(e, 0x14, SHADER_MAP_VTABLE, 0, 0, 0), stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_bac0,
        texturing_property::extra_map_save_binary(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[TRANSFORM_SAVE])
    .control_words(&[MAIN_THREAD])
    .setup(|e, _| {
        setup_world(e);
        let stream = make_stream(e, 0x1402_0005, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        vec![make_map(e, 0x14, SHADER_MAP_VTABLE, 0x3100, 0, 0), stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_bdd0,
        texturing_property::get_viewer_strings(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC, ARRAY_SET_AT, ARRAY_ADD])
    .control_words(ROUNDING_BY_THREAD)
    .setup(|e, _| {
        setup_world(e);
        let m0 = make_map(e, 0x10, MAP_VTABLE, 0x2301, 0x1111, 0);
        let m5 = make_map(e, 0x28, SLOT_5_MAP_VTABLE, 0x1200, 0x2222, 0);
        e.mem.set_u32(m5 + 0x10, SIGNALLING_NAN);
        let m7 = make_map(e, 0x14, SLOT_7_MAP_VTABLE, 0x3402, 0x3333, 0);
        e.mem.set_f32(m7 + 0x10, 0.75);
        let m8 = make_map(e, 0x10, MAP_VTABLE, 0x0103, 0x4444, 0);
        let s0 = make_map(e, 0x14, SHADER_MAP_VTABLE, 0x3104, 0x5555, 0);
        e.mem.set_u32(s0 + 0x10, 42);
        let prop = make_prop_with_maps(e, &[m0, 0, 0, 0, 0, m5, 0, m7, m8], Some(&[s0]));
        let strings = make_viewer_strings(e, 2, 4);
        vec![prop, strings]
    })
    .run()
    .assert_same();
}
