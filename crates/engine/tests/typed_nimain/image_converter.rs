//! Differential tests for `NiImageConverter` (`00a76640`..`00a76c10`).

use super::math_world::{object_world, stream_lifecycle_doubles, STREAM_LIFECYCLE};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{image_converter, NIMAIN};

const PLATFORM_DIRECTORY: u32 = 0x011f_4a78;
const IMAGE_CONVERTER_SLOT: u32 = 0x011f_4a7c;
const EMPTY_FIXED_STRING: u32 = 0x0109_b220;
const NI_ALLOC: u32 = 0x00aa_1070;
const NI_FREE: u32 = 0x00aa_10f0;
const NI_NEW: u32 = 0x00aa_13e0;
const NI_SIZED_DELETE: u32 = 0x00aa_1460;
const NI_FILE_GET_FILE: u32 = 0x00aa_1a20;
const FILENAME_CONSTRUCT: u32 = 0x00aa_27d0;
const FILENAME_JOIN: u32 = 0x00aa_29d0;
const MEMCPY: u32 = 0x00ec_44d0;
const STRCPY_S: u32 = 0x00ec_65a6;
const STRNCPY_S: u32 = 0x00ec_8d5f;
const GET_FIXED_STRING: u32 = 0x00a5_b690;
const FORMAT_EQUAL: u32 = 0x00a7_6540;
const FORMAT_DIFFERENT: u32 = 0x00a7_65c0;
const MEMORY_ALLOC: u32 = 0x00aa_3e40;
const MEMORY_FREE: u32 = 0x00aa_4060;
const FAKE_DELETE: u32 = 0x00ff_28c0;
const FAKE_FILE_DEL: u32 = 0x00ff_28c4;
const FAKE_FILE_GOOD: u32 = 0x00ff_28c8;
const FAKE_CAN_READ: u32 = 0x00ff_28cc;
const FAKE_READ_FILE: u32 = 0x00ff_28d0;
const FAKE_READ_HEADER: u32 = 0x00ff_28d4;

fn make_counted(e: &mut Engine, refs: u32) -> u32 {
    let vt = e.mem.alloc(0x10);
    e.mem.set_u32(vt + 4, FAKE_DELETE);
    let obj = e.mem.alloc(0x10);
    e.mem.set_u32(obj, vt);
    e.mem.set_u32(obj + 4, refs);
    obj
}

fn make_pixel_data(e: &mut Engine, w: u32, h: u32, levels: u32, pal: u32) -> u32 {
    let pd = e.mem.alloc(0x74);
    let widths = e.mem.alloc(16);
    let heights = e.mem.alloc(16);
    let offsets = e.mem.alloc(20);
    let pixels = e.mem.alloc(64);
    e.mem.set_u32(widths, w);
    e.mem.set_u32(heights, h);
    for lvl in 0..=levels {
        e.mem.set_u32(offsets + 4 * lvl, lvl * 8);
    }
    e.mem.set_u32(pd + 0x4c, pal);
    e.mem.set_u32(pd + 0x50, pixels);
    e.mem.set_u32(pd + 0x54, widths);
    e.mem.set_u32(pd + 0x58, heights);
    e.mem.set_u32(pd + 0x5c, offsets);
    e.mem.set_u32(pd + 0x60, levels);
    pd
}

#[test]
fn image_converter_lifecycle_singleton_and_palette() {
    Diff::new(entry!(
        0x00a7_6640,
        image_converter::get_image_converter() -> Ptr
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .setup(|e, _| {
        object_world(e);
        e.mem.set_u32(IMAGE_CONVERTER_SLOT, 0x1234_5678);
        vec![]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a7_6650, image_converter::construct(Ptr) -> Ptr))
        .family(&NIMAIN)
        .goes_by_address(STREAM_LIFECYCLE)
        .control_words(&[MAIN_THREAD])
        .setup(|e, _| {
            object_world(e);
            stream_lifecycle_doubles(e);
            vec![e.mem.alloc(0x780)]
        })
        .run()
        .assert_same();
}

fn setup_destruct(
    e: &mut Engine,
    c: &engine_core::typed::diff::Case,
    with_delete: bool,
) -> Vec<u32> {
    object_world(e);
    stream_lifecycle_doubles(e);
    e.register(NI_FREE, |_, _| Ret::default());
    e.register(NI_SIZED_DELETE, |_, _| Ret::default());
    e.register(MEMORY_FREE, |_, _| Ret::default());
    if c.word(0) & 2 != 0 {
        let dir = e.mem.alloc(0x10);
        e.mem.set_u32(PLATFORM_DIRECTORY, dir);
    } else {
        e.mem.set_u32(PLATFORM_DIRECTORY, 0);
    }
    let this = e.mem.alloc(0x780);
    if with_delete {
        vec![this, c.word(0) & 1]
    } else {
        vec![this]
    }
}

#[test]
fn image_converter_destruction_singleton_and_palette() {
    Diff::new(entry!(0x00a7_6680, image_converter::destruct(Ptr)))
        .family(&NIMAIN)
        .goes_by_address(STREAM_LIFECYCLE)
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 2])])
        .setup(|e, c| setup_destruct(e, c, false))
        .goes_by_address(&[0x00a6_44a0])
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a7_6bb0,
        image_converter::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(STREAM_LIFECYCLE)
    .goes_by_address(&[NI_SIZED_DELETE])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| setup_destruct(e, c, true))
    .goes_by_address(&[0x00a6_44a0])
    .run()
    .assert_same();

    Diff::new(entry!(0x00a7_6ab0, image_converter::init_default()))
        .family(&NIMAIN)
        .goes_by_address(STREAM_LIFECYCLE)
        .goes_by_address(&[NI_NEW])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            object_world(e);
            stream_lifecycle_doubles(e);
            e.register(FAKE_DELETE, |_, _| Ret::default());
            let prev = make_counted(e, 1);
            e.mem.set_u32(IMAGE_CONVERTER_SLOT, prev);
            let ok = c.word(0) != 0;
            e.register_double(NI_NEW, move |e, a| {
                if ok { e.mem.alloc(a[0]) } else { 0 }.into_ret()
            });
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a7_6b30, image_converter::shutdown_default()))
        .family(&NIMAIN)
        .goes_by_address(STREAM_LIFECYCLE)
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            object_world(e);
            stream_lifecycle_doubles(e);
            e.register(FAKE_DELETE, |_, _| Ret::default());
            let cur = match c.word(0) {
                0 => 0,
                1 => make_counted(e, 1),
                _ => make_counted(e, 2),
            };
            e.mem.set_u32(IMAGE_CONVERTER_SLOT, cur);
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a7_6b60,
        image_converter::set_image_converter(Ptr)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        object_world(e);
        e.register(FAKE_DELETE, |_, _| Ret::default());
        let old = make_counted(e, 1);
        let new = make_counted(e, 1);
        e.mem.set_u32(IMAGE_CONVERTER_SLOT, old);
        let arg = match c.word(0) {
            0 => old,
            1 => 0,
            _ => new,
        };
        vec![arg]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_6a60,
        image_converter::set_pixel_data_palette(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        object_world(e);
        e.register(FAKE_DELETE, |_, _| Ret::default());
        let this = e.mem.alloc(0x74);
        let old = make_counted(e, 1);
        let new = make_counted(e, 1);
        e.mem.set_u32(this + 0x4c, old);
        let arg = match c.word(0) {
            0 => old,
            1 => 0,
            _ => new,
        };
        vec![this, arg]
    })
    .run()
    .assert_same();
}

#[test]
fn image_converter_io_filenames_and_pixel_conversion() {
    Diff::new(entry!(
        0x00a7_66d0,
        image_converter::read_image_file_info(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[FILENAME_CONSTRUCT, NI_FILE_GET_FILE, 0x00a7_65c0])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        e.register(FILENAME_CONSTRUCT, |_, a| a[0].into_ret());
        e.register_double(FAKE_CAN_READ, move |_, _| u32::from(mode >= 1).into_ret());
        e.register_double(FAKE_FILE_GOOD, move |_, _| u32::from(mode >= 3).into_ret());
        e.register(FAKE_FILE_DEL, |_, _| Ret::default());
        e.register_double(FAKE_READ_HEADER, move |_, _| {
            u32::from(mode == 4).into_ret()
        });
        let fvt = e.mem.alloc(0x10);
        e.mem.set_u32(fvt, FAKE_FILE_DEL);
        e.mem.set_u32(fvt + 4, FAKE_FILE_GOOD);
        let file = e.mem.alloc(0x10);
        e.mem.set_u32(file, fvt);
        e.register_double(NI_FILE_GET_FILE, move |_, _| {
            if mode >= 2 { file } else { 0 }.into_ret()
        });
        let rvt = e.mem.alloc(0x20);
        e.mem.set_u32(rvt + 4, FAKE_CAN_READ);
        e.mem.set_u32(rvt + 0x0c, FAKE_READ_HEADER);
        let this = e.mem.alloc(0x780);
        e.mem.set_u32(this + 0x80, rvt);
        vec![this, 0x100, 0x200, 0x300, 0x400, 0x500, 0x600]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_67c0,
        image_converter::read_image_file(Ptr, Ptr, Ptr, Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[FILENAME_CONSTRUCT, NI_FILE_GET_FILE, 0x00a7_65c0])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, c| {
        let mode = c.word(0);
        e.register(FILENAME_CONSTRUCT, |_, a| a[0].into_ret());
        e.register_double(FAKE_CAN_READ, move |_, _| u32::from(mode >= 2).into_ret());
        e.register_double(FAKE_FILE_GOOD, move |_, _| u32::from(mode >= 4).into_ret());
        e.register(FAKE_FILE_DEL, |_, _| Ret::default());
        e.register(FAKE_READ_FILE, |_, _| 0x7777u32.into_ret());
        let fvt = e.mem.alloc(0x10);
        e.mem.set_u32(fvt, FAKE_FILE_DEL);
        e.mem.set_u32(fvt + 4, FAKE_FILE_GOOD);
        let file = e.mem.alloc(0x10);
        e.mem.set_u32(file, fvt);
        e.register_double(NI_FILE_GET_FILE, move |_, _| {
            if mode >= 3 { file } else { 0 }.into_ret()
        });
        let rvt = e.mem.alloc(0x20);
        e.mem.set_u32(rvt + 4, FAKE_CAN_READ);
        e.mem.set_u32(rvt + 8, FAKE_READ_FILE);
        let this = e.mem.alloc(0x780);
        e.mem.set_u32(this + 0x80, rvt);
        let given = if mode == 1 || mode == 5 { file } else { 0 };
        vec![this, 0x100, 0x200, given]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_6890,
        image_converter::can_convert_pixel_data(Ptr, Ptr, Ptr) -> bool
    ))
    .goes_by_address(&[0x00a7_65c0])
    .family(&NIMAIN)
    .goes_by_address(&[FORMAT_EQUAL])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        let ans = c.word(0);
        e.register_double(FORMAT_EQUAL, move |_, _| ans.into_ret());
        vec![0x100, 0x200, 0x300]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_68b0,
        image_converter::convert_filename_to_platform_specific(Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[
        NI_ALLOC,
        FILENAME_CONSTRUCT,
        STRCPY_S,
        FILENAME_JOIN,
        STRNCPY_S,
        0x00a7_65c0,
    ])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        object_world(e);
        e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0]).into_ret());
        e.register(FILENAME_CONSTRUCT, |_, a| a[0].into_ret());
        e.register(STRCPY_S, |_, _| 0u32.into_ret());
        e.register(FILENAME_JOIN, |_, _| 1u32.into_ret());
        e.register(STRNCPY_S, |_, _| 0u32.into_ret());
        let name = e.mem.alloc(0x20);
        e.mem.write(name, b"textures/rock.dds\0");
        if c.word(0) != 0 {
            let dir = e.mem.alloc(0x10);
            e.mem.write(dir, b"pc\0");
            e.mem.set_u32(PLATFORM_DIRECTORY, dir);
        } else {
            e.mem.set_u32(PLATFORM_DIRECTORY, 0);
        }
        vec![name]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_6960,
        image_converter::convert_filename_to_platform_specific_fixed(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[FILENAME_CONSTRUCT, STRCPY_S, FILENAME_JOIN, 0x00a7_65c0])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        object_world(e);
        e.register(FILENAME_CONSTRUCT, |_, a| a[0].into_ret());
        e.register(STRCPY_S, |_, _| 0u32.into_ret());
        e.register(FILENAME_JOIN, |_, _| 1u32.into_ret());
        let empty = e.mem.alloc(0x10) + 8;
        let h_src = e.mem.alloc(0x10) + 8;
        let h_old = e.mem.alloc(0x10) + 8;
        let h_new = e.mem.alloc(0x10) + 8;
        e.mem.set_u32(EMPTY_FIXED_STRING, empty);
        e.mem.set_u32(h_src - 8, 2);
        e.mem.set_u32(h_old - 8, 2);
        e.register_double(GET_FIXED_STRING, move |_, _| h_new.into_ret());
        let src = e.mem.alloc(4);
        let dst = e.mem.alloc(4);
        e.mem.set_u32(src, h_src);
        e.mem
            .set_u32(dst, if c.word(0) == 1 { h_src } else { h_old });
        if c.word(0) == 2 {
            let dir = e.mem.alloc(0x10);
            e.mem.set_u32(PLATFORM_DIRECTORY, dir);
        } else {
            e.mem.set_u32(PLATFORM_DIRECTORY, 0);
        }
        vec![src, dst]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_6c10,
        image_converter::convert_pixel_data(Ptr, Ptr, Ptr, Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_NEW, NI_ALLOC, MEMCPY, 0x00a7_65c0, FORMAT_EQUAL])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .setup(|e, c| {
        object_world(e);
        let mode = c.word(0);
        e.register(FAKE_DELETE, |_, _| Ret::default());
        e.register(MEMORY_ALLOC, |e, a| e.mem.alloc(a[1].max(4)).into_ret());
        e.register(MEMORY_FREE, |_, _| Ret::default());
        e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0].max(4)).into_ret());
        e.register(MEMCPY, |e, a| {
            for i in 0..a[2] {
                let b = e.mem.u8(a[1] + i);
                e.mem.set_u8(a[0] + i, b);
            }
            a[0].into_ret()
        });
        e.register_double(FORMAT_DIFFERENT, move |_, _| {
            u32::from(mode == 0).into_ret()
        });
        e.register_double(FORMAT_EQUAL, move |_, _| u32::from(mode != 2).into_ret());
        let new_ok = mode != 3 && mode != 7;
        e.register_double(NI_NEW, move |e, a| {
            if new_ok { e.mem.alloc(a[0]) } else { 0 }.into_ret()
        });
        let pal_src = if mode >= 5 {
            let full = e.mem.alloc(0x24);
            e.mem.set_u32(full + 4, 1);
            let entries = e.mem.alloc(16);
            e.mem.set_u32(full + 0x0c, 2);
            e.mem.set_u32(full + 0x14, entries);
            full
        } else {
            0
        };
        let pal_dst = if mode == 5 {
            let full = e.mem.alloc(0x24);
            e.mem.set_u32(full + 4, 1);
            let entries = e.mem.alloc(16);
            e.mem.set_u32(full + 0x0c, 2);
            e.mem.set_u32(full + 0x14, entries);
            full
        } else {
            0
        };
        let src = make_pixel_data(e, 64, 64, 2, pal_src);
        let dst = match mode {
            1 => src,
            2 | 3 => 0,
            _ => make_pixel_data(e, 64, 64, 2, pal_dst),
        };
        let fmt = e.mem.alloc(0x44);
        vec![e.mem.alloc(0x10), src, fmt, dst, 0]
    })
    .run()
    .assert_same();
}
