//! Differential tests for `NiDevImageConverter` (`gamebryo-023`, 55 functions):
//! lifecycle, reader list, file probing/loading, DX9/Xenon/PS3 pixel format selection,
//! mipmap & bump-map generation, and all 28 pixel row converters.

use super::math_world::{object_world, pool_world};
use crate::configure::Configure;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::nimain::{dev_image_converter, NIMAIN};

const FORMAT_PAL4: u32 = 0x011a_a180;
const FORMAT_PALA4: u32 = 0x011a_a1c8;
const FORMAT_PAL8: u32 = 0x011a_a210;
const FORMAT_PALA8: u32 = 0x011a_a258;
const FORMAT_RGBA32: u32 = 0x011a_a2a0;
const FORMAT_RGB24: u32 = 0x011a_a2e8;
const FORMAT_RGBA16: u32 = 0x011a_a330;
const FORMAT_BGRA16: u32 = 0x011a_a3c0;
const FORMAT_BUMP16: u32 = 0x011a_a408;
const FORMAT_BUMPLUMA32: u32 = 0x011a_a450;

const LOCK_TAKE: u32 = 0x0040_fbf0;
const LIST_ITEM_NEW: u32 = 0x0043_a010;
const NI_POINTER_ASSIGN: u32 = 0x00a5_f860;
const FORMAT_COMPONENT_MASK: u32 = 0x00a6_2190;
const FORMAT_COMPONENT_SHIFT: u32 = 0x00a6_2230;
const FORMAT_EQUALS: u32 = 0x00a7_6540;
const FORMAT_COMPARE_COMPAT: u32 = 0x00a7_65c0;
const MEMBER_CODEC_CONSTRUCT: u32 = 0x00a8_bd20;
const TGA_READER_CONSTRUCT: u32 = 0x00a8_d750;
const BMP_READER_CONSTRUCT: u32 = 0x00a8_e410;
const NI_ALLOC: u32 = 0x00aa_1070;
const NI_FREE: u32 = 0x00aa_10f0;
const NI_NEW: u32 = 0x00aa_13e0;
const NI_SIZED_DELETE: u32 = 0x00aa_1460;
const NI_FILE_GET_FILE: u32 = 0x00aa_1a20;
const NI_FILENAME_CONSTRUCT: u32 = 0x00aa_27d0;
const PATH_STANDARDIZE: u32 = 0x00aa_2a00;
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
const NI_POINTER_RELEASE: u32 = 0x00b6_6f20;
const POINTER_LIST_REMOVE_ALL: u32 = 0x00b7_1300;
const CRT_EMPTY: u32 = 0x00a2_9680;
const CRT_MEMCPY: u32 = 0x00ec_44d0;
const CRT_STRCPY_S: u32 = 0x00ec_65a6;

const FAKE_DELETE_THIS: u32 = 0x00ff_7200;
const FAKE_READER_DELETE: u32 = 0x00ff_7204;
const FAKE_READER_CAN_READ_NO: u32 = 0x00ff_7208;
const FAKE_READER_CAN_READ_YES: u32 = 0x00ff_720c;
const FAKE_READER_READ_NONE: u32 = 0x00ff_7210;
const FAKE_READER_READ_OK: u32 = 0x00ff_7214;
const FAKE_READER_INFO_NO: u32 = 0x00ff_7218;
const FAKE_READER_INFO_YES: u32 = 0x00ff_721c;
const FAKE_FILE_DELETE: u32 = 0x00ff_7220;
const FAKE_FILE_BAD: u32 = 0x00ff_7224;
const FAKE_FILE_GOOD: u32 = 0x00ff_7228;
const FAKE_CONV_ALPHA: u32 = 0x00ff_722c;
const FAKE_CONV_NON_ALPHA: u32 = 0x00ff_7230;
const FAKE_CONV_CAN_CONVERT: u32 = 0x00ff_7234;
const FAKE_CONV_CONVERT_FMT: u32 = 0x00ff_7238;
const FAKE_CONV_PALETTIZE: u32 = 0x00ff_723c;
const FAKE_CONV_FIND_CLOSEST: u32 = 0x00ff_7240;
const FAKE_CONV_DX9: u32 = 0x00ff_7244;
const FAKE_CONV_XENON: u32 = 0x00ff_7248;
const FAKE_CONV_PS3: u32 = 0x00ff_724c;
const FAKE_CONV_READ_INFO: u32 = 0x00ff_7250;
const FAKE_CONV_READ_FILE: u32 = 0x00ff_7254;

fn setup_world(e: &mut Engine) {
    object_world(e);
    pool_world(e, 4);
    e.map(0x011a_9000, 0x3000);
    e.mem.set_u32(0x011a_9b0c, 0x1402_0007);
    e.map(0x0109_d000, 0x1000);
    e.mem.set_u32(0x0109_dbb4, FAKE_DELETE_THIS);
    for (i, &(fmt, bpp, kind)) in [
        (FORMAT_PAL4, 4u8, 2u32),
        (FORMAT_PALA4, 4, 3),
        (FORMAT_PAL8, 8, 2),
        (FORMAT_PALA8, 8, 3),
        (FORMAT_RGBA32, 32, 1),
        (FORMAT_RGB24, 24, 0),
        (FORMAT_RGBA16, 16, 1),
        (FORMAT_BGRA16, 16, 1),
        (FORMAT_BUMP16, 16, 8),
        (FORMAT_BUMPLUMA32, 32, 9),
    ]
    .iter()
    .enumerate()
    {
        e.mem.set_u8(fmt, 1);
        e.mem.set_u8(fmt + 1, bpp);
        e.mem.set_u32(fmt + 4, kind);
        e.mem.set_u32(fmt + 0x40, (i as u32) + 1);
    }

    e.register(MEMORY_ALLOCATE, |e, a| e.mem.alloc(a[1].max(1)).into_ret());
    e.register(MEMORY_DEALLOCATE, |_, _| Ret::default());
    e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
    e.register(NI_FREE, |_, _| Ret::default());
    e.register(NI_NEW, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
    e.register(NI_SIZED_DELETE, |_, _| Ret::default());
    e.register(LIST_ITEM_NEW, |e, _| e.mem.alloc(0x0c).into_ret());
    e.register(MEMBER_CODEC_CONSTRUCT, |_, a| a[0].into_ret());
    e.register(TGA_READER_CONSTRUCT, |_, a| a[0].into_ret());
    e.register(BMP_READER_CONSTRUCT, |_, a| a[0].into_ret());
    e.register(POINTER_LIST_REMOVE_ALL, |_, _| Ret::default());
    e.register(CRT_EMPTY, |_, _| Ret::default());
    e.register(CRT_STRCPY_S, |e, a| {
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
    e.register(PATH_STANDARDIZE, |_, _| 1u32.into_ret());
    e.register(NI_FILENAME_CONSTRUCT, |_, a| a[0].into_ret());
    e.register(CRT_MEMCPY, |e, a| {
        for i in 0..a[2] {
            let b = e.mem.u8(a[1] + i);
            e.mem.set_u8(a[0] + i, b);
        }
        a[0].into_ret()
    });
    e.register(NI_POINTER_ASSIGN, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        a[0].into_ret()
    });
    e.register(NI_POINTER_RELEASE, |e, a| {
        e.mem.set_u32(a[0], 0);
        Ret::default()
    });
    e.register(FORMAT_EQUALS, |e, a| {
        let same = a[0] == a[1]
            || (e.mem.u32(a[0] + 0x40) != 0 && e.mem.u32(a[0] + 0x40) == e.mem.u32(a[1] + 0x40));
        u32::from(same).into_ret()
    });
    e.register(FORMAT_COMPARE_COMPAT, |e, a| {
        let diff = e.mem.u32(a[0] + 0x40) != e.mem.u32(a[1] + 0x40);
        u32::from(diff).into_ret()
    });
    e.register(FORMAT_COMPONENT_MASK, |e, a| {
        // Store mock masks at format + 0x20..0x30 or compute from component index.
        let m = e.mem.u32(a[0] + 0x18 + a[1] * 0x0c);
        m.into_ret()
    });
    e.register(FORMAT_COMPONENT_SHIFT, |e, a| {
        let s = e.mem.u8(a[0] + 0x1d + a[1] * 0x0c);
        u32::from(s).into_ret()
    });
    e.register(FAKE_DELETE_THIS, |_, _| Ret::default());
    e.register(FAKE_READER_DELETE, |_, _| Ret::default());
    e.register(FAKE_READER_CAN_READ_NO, |_, _| 0u32.into_ret());
    e.register(FAKE_READER_CAN_READ_YES, |_, _| 1u32.into_ret());
    e.register(FAKE_READER_READ_NONE, |_, _| 0u32.into_ret());
    e.register(FAKE_READER_READ_OK, |_, _| 0x5555_1234u32.into_ret());
    e.register(FAKE_READER_INFO_NO, |_, _| 0u32.into_ret());
    e.register(FAKE_READER_INFO_YES, |_, _| 1u32.into_ret());
    e.register(FAKE_FILE_DELETE, |_, _| Ret::default());
    e.register(FAKE_FILE_BAD, |_, _| 0u32.into_ret());
    e.register(FAKE_FILE_GOOD, |_, _| 1u32.into_ret());
    e.register(FAKE_CONV_DX9, |_, _| 0x1111_0001u32.into_ret());
    e.register(FAKE_CONV_XENON, |_, _| 0x1111_0002u32.into_ret());
    e.register(FAKE_CONV_PS3, |_, _| 0x1111_0003u32.into_ret());
}

fn make_pixel_bits(e: &mut Engine, masks: [u32; 4], shifts: [u8; 4], rights: [u8; 4]) -> u32 {
    let bits = e.mem.alloc(0x18);
    for i in 0..4u32 {
        e.mem.set_u32(bits + 4 * i, masks[i as usize]);
        e.mem.set_u8(bits + 0x10 + i, shifts[i as usize]);
        e.mem.set_u8(bits + 0x14 + i, rights[i as usize]);
    }
    bits
}

fn make_palette(e: &mut Engine, count: u32) -> u32 {
    let pal = e.mem.alloc(0x24);
    let entries = e.mem.alloc(count * 4);
    for i in 0..count {
        e.mem
            .set_u8(entries + 4 * i, (i.wrapping_mul(17) & 0xff) as u8);
        e.mem
            .set_u8(entries + 4 * i + 1, (i.wrapping_mul(31) & 0xff) as u8);
        e.mem
            .set_u8(entries + 4 * i + 2, (i.wrapping_mul(53) & 0xff) as u8);
        e.mem
            .set_u8(entries + 4 * i + 3, (i.wrapping_mul(71) & 0xff) as u8);
    }
    e.mem.set_u32(pal + 0x0c, count);
    e.mem.set_u32(pal + 0x14, entries);
    pal
}

fn make_pixel_data(
    e: &mut Engine,
    width: u32,
    height: u32,
    levels: u32,
    bpp: u8,
    kind: u32,
    tag_fmt: u32,
) -> u32 {
    let bytes_per_pixel = u32::from(bpp).div_ceil(8);
    let vt = e.mem.alloc(0x10);
    e.mem.set_u32(vt, FAKE_DELETE_THIS);
    e.mem.set_u32(vt + 4, FAKE_DELETE_THIS);
    let data = e.mem.alloc(0x74);
    e.mem.set_u32(data, vt);
    e.mem.set_u32(data + 4, 1);
    e.mem.set_u8(data + 8, 1);
    e.mem.set_u8(data + 9, bpp);
    e.mem.set_u32(data + 0x0c, kind);
    if tag_fmt != 0 {
        e.mem.set_u32(data + 8 + 0x40, e.mem.u32(tag_fmt + 0x40));
    }
    let widths = e.mem.alloc((levels + 1) * 4);
    let heights = e.mem.alloc((levels + 1) * 4);
    let offsets = e.mem.alloc((levels + 1) * 4);
    let mut cur_w = width;
    let mut cur_h = height;
    let mut off = 0u32;
    for l in 0..levels {
        e.mem.set_u32(widths + 4 * l, cur_w);
        e.mem.set_u32(heights + 4 * l, cur_h);
        e.mem.set_u32(offsets + 4 * l, off);
        off += cur_w * cur_h * bytes_per_pixel;
        cur_w = (cur_w / 2).max(1);
        cur_h = (cur_h / 2).max(1);
    }
    e.mem.set_u32(offsets + 4 * levels, off);
    let total = off.max(16);
    let pixels = e.mem.alloc(total);
    for i in 0..total {
        e.mem.set_u8(pixels + i, ((i * 29 + 7) & 0xff) as u8);
    }
    e.mem.set_u32(data + 0x50, pixels);
    e.mem.set_u32(data + 0x54, widths);
    e.mem.set_u32(data + 0x58, heights);
    e.mem.set_u32(data + 0x5c, offsets);
    e.mem.set_u32(data + 0x60, levels);
    e.mem.set_u32(data + 0x6c, 1);
    data
}

fn make_reader(e: &mut Engine, can_read: u32, read_fn: u32, info_fn: u32) -> u32 {
    let vt = e.mem.alloc(0x18);
    e.mem.set_u32(vt, FAKE_READER_DELETE);
    e.mem.set_u32(vt + 4, can_read);
    e.mem.set_u32(vt + 8, read_fn);
    e.mem.set_u32(vt + 0x0c, info_fn);
    let r = e.mem.alloc(0x10);
    e.mem.set_u32(r, vt);
    r
}

fn make_file(e: &mut Engine, ok_fn: u32) -> u32 {
    let vt = e.mem.alloc(0x10);
    e.mem.set_u32(vt, FAKE_FILE_DELETE);
    e.mem.set_u32(vt + 4, ok_fn);
    let f = e.mem.alloc(0x10);
    e.mem.set_u32(f, vt);
    f
}

fn attach_readers(e: &mut Engine, conv: u32, readers: &[u32]) {
    let list = conv + 0x990;
    let mut prev = 0u32;
    let mut head = 0u32;
    for &r in readers {
        let item = e.mem.alloc(0x0c);
        e.mem.set_u32(item + 4, prev);
        e.mem.set_u32(item + 8, r);
        if prev != 0 {
            e.mem.set_u32(prev, item);
        } else {
            head = item;
        }
        prev = item;
    }
    e.mem.set_u32(list, head);
    e.mem.set_u32(list + 4, prev);
    e.mem.set_u32(list + 8, readers.len() as u32);
}

fn set_format_masks(e: &mut Engine, fmt: u32, masks: [u32; 4], shifts: [u8; 4], bits: [u8; 4]) {
    for i in 0..4u32 {
        let base = fmt + 0x14 + i * 0x0c;
        e.mem.set_u32(base, i);
        e.mem.set_u32(base + 4, masks[i as usize]);
        e.mem.set_u8(base + 8, bits[i as usize]);
        e.mem.set_u8(base + 9, shifts[i as usize]);
    }
}

#[test]
fn lifecycle_and_reader_list() {
    Diff::new(entry!(
        0x00a7_b110,
        dev_image_converter::construct(Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(super::math_world::STREAM_LIFECYCLE)
    .goes_by_address(&[
        LIST_ITEM_NEW,
        MEMBER_CODEC_CONSTRUCT,
        TGA_READER_CONSTRUCT,
        BMP_READER_CONSTRUCT,
    ])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_world(e);
        super::math_world::stream_lifecycle_doubles(e);
        if c.word(0) == 0 {
            e.register(MEMORY_ALLOCATE, |_, _| 0u32.into_ret());
        }
        vec![e.mem.alloc(0xa00)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a7_aff0, dev_image_converter::destruct(Ptr)))
        .family(&NIMAIN)
        .goes_by_address(super::math_world::STREAM_LIFECYCLE)
        .goes_by_address(&[LOCK_TAKE, CRT_EMPTY, NI_FREE, POINTER_LIST_REMOVE_ALL])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            setup_world(e);
            super::math_world::stream_lifecycle_doubles(e);
            let conv = e.mem.alloc(0xa00);
            if c.word(0) == 1 {
                let r1 = make_reader(
                    e,
                    FAKE_READER_CAN_READ_YES,
                    FAKE_READER_READ_OK,
                    FAKE_READER_INFO_YES,
                );
                attach_readers(e, conv, &[r1, 0]);
            }
            vec![conv]
        })
        .goes_by_address(&[0x00a6_44a0])
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a7_b260,
        dev_image_converter::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(super::math_world::STREAM_LIFECYCLE)
    .goes_by_address(&[
        LOCK_TAKE,
        CRT_EMPTY,
        NI_FREE,
        NI_SIZED_DELETE,
        POINTER_LIST_REMOVE_ALL,
    ])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_world(e);
        super::math_world::stream_lifecycle_doubles(e);
        vec![e.mem.alloc(0xa00), c.word(0)]
    })
    .goes_by_address(&[0x00a6_44a0])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_b0a0,
        dev_image_converter::get_image_reader_list(Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .setup(|e, _| vec![e.mem.alloc(0xa00)])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_b0b0,
        dev_image_converter::add_reader(Ptr, u32)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[LIST_ITEM_NEW])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_world(e);
        let conv = e.mem.alloc(0xa00);
        if c.word(0) == 1 {
            attach_readers(e, conv, &[0x1234_0000]);
        }
        vec![conv, 0x5678_0000]
    })
    .run()
    .assert_same();
}

#[test]
fn format_predicates_and_pixel_bits() {
    Diff::new(entry!(
        0x00a7_7920,
        dev_image_converter::is_power_of_two(u32) -> bool
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 15, 16, 0x8000_0000, u32::MAX])])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_7940,
        dev_image_converter::format_is_palettized(Ptr) -> u32
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 8])])
    .setup(|e, c| {
        let fmt = e.mem.alloc(0x44);
        e.mem.set_u32(fmt + 4, c.word(0));
        vec![fmt]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_7960,
        dev_image_converter::format_is_compressed(Ptr) -> u32
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Of(&[0, 3, 4, 5, 6, 7, u32::MAX])])
    .setup(|e, c| {
        let fmt = e.mem.alloc(0x44);
        e.mem.set_u32(fmt + 4, c.word(0));
        vec![fmt]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_7980,
        dev_image_converter::format_get_bits(Ptr, u32) -> u8
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Of(&[0, 2, 3, 9])])
    .setup(|e, c| {
        let fmt = e.mem.alloc(0x44);
        set_format_masks(
            e,
            fmt,
            [0xff, 0xff00, 0x00ff_0000, 0xff00_0000],
            [0, 8, 16, 24],
            [5, 6, 5, 0],
        );
        vec![fmt, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_79b0,
        dev_image_converter::pixel_bits_construct(Ptr, Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[0x00a6_2230])
    .setup(|e, _| {
        setup_world(e);
        let fmt = e.mem.alloc(0x44);
        set_format_masks(
            e,
            fmt,
            [0xf800, 0x07e0, 0x001f, 0],
            [11, 5, 0, 0],
            [5, 6, 5, 0],
        );
        vec![e.mem.alloc(0x18), fmt]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_8010,
        dev_image_converter::is_alpha_mipmap_format(Ptr, u32) -> bool
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Of(&[
        FORMAT_PALA4,
        FORMAT_PALA8,
        FORMAT_RGBA32,
        FORMAT_RGB24,
    ])])
    .setup(|e, c| {
        setup_world(e);
        vec![e.mem.alloc(0x10), c.word(0)]
    })
    .goes_by_address(&[0x00a7_6540])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_8050,
        dev_image_converter::is_non_alpha_mipmap_format(Ptr, u32) -> bool
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Of(&[
        FORMAT_PAL4,
        FORMAT_PAL8,
        FORMAT_RGB24,
        FORMAT_RGBA32,
    ])])
    .setup(|e, c| {
        setup_world(e);
        vec![e.mem.alloc(0x10), c.word(0)]
    })
    .goes_by_address(&[0x00a7_6540])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_6d40,
        dev_image_converter::is_supported_mipmap_format(Ptr, u32) -> bool
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let mode = c.word(0);
        e.register_double(FAKE_CONV_ALPHA, move |_, _| u32::from(mode == 1).into_ret());
        e.register_double(FAKE_CONV_NON_ALPHA, move |_, _| {
            u32::from(mode == 2).into_ret()
        });
        let vt = e.mem.alloc(0x30);
        e.mem.set_u32(vt + 0x20, FAKE_CONV_ALPHA);
        e.mem.set_u32(vt + 0x24, FAKE_CONV_NON_ALPHA);
        let conv = e.mem.alloc(0x10);
        e.mem.set_u32(conv, vt);
        vec![conv, FORMAT_RGBA32]
    })
    .run()
    .assert_same();
}

#[test]
fn file_probing_and_loading() {
    Diff::new(entry!(
        0x00a7_7ae0,
        dev_image_converter::can_read_image_file(Ptr, u32) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[
        NI_FILE_GET_FILE,
        NI_FILENAME_CONSTRUCT,
        PATH_STANDARDIZE,
        CRT_STRCPY_S,
    ])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        setup_world(e);
        let conv = e.mem.alloc(0xa00);
        let r_no = make_reader(
            e,
            FAKE_READER_CAN_READ_NO,
            FAKE_READER_READ_NONE,
            FAKE_READER_INFO_NO,
        );
        let r_yes = make_reader(
            e,
            FAKE_READER_CAN_READ_YES,
            FAKE_READER_READ_OK,
            FAKE_READER_INFO_YES,
        );
        match c.word(0) {
            0 => attach_readers(e, conv, &[r_no]),
            1 => {
                attach_readers(e, conv, &[r_no, r_yes]);
                e.register(NI_FILE_GET_FILE, |_, _| 0u32.into_ret());
            }
            2 => {
                attach_readers(e, conv, &[r_yes]);
                let f = make_file(e, FAKE_FILE_BAD);
                e.register_double(NI_FILE_GET_FILE, move |_, _| f.into_ret());
            }
            _ => {
                attach_readers(e, conv, &[r_yes]);
                let f = make_file(e, FAKE_FILE_GOOD);
                e.register_double(NI_FILE_GET_FILE, move |_, _| f.into_ret());
            }
        }
        let name = e.mem.alloc(16);
        e.mem.set_cstr(name, b"tex.dds");
        vec![conv, name]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_7bd0,
        dev_image_converter::read_image_file_info(Ptr, u32, u32, u32, u32, u32, u32) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[
        NI_FILE_GET_FILE,
        NI_FILENAME_CONSTRUCT,
        PATH_STANDARDIZE,
        CRT_STRCPY_S,
    ])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        setup_world(e);
        let conv = e.mem.alloc(0xa00);
        let r_no = make_reader(
            e,
            FAKE_READER_CAN_READ_NO,
            FAKE_READER_READ_NONE,
            FAKE_READER_INFO_NO,
        );
        let r_fail = make_reader(
            e,
            FAKE_READER_CAN_READ_YES,
            FAKE_READER_READ_NONE,
            FAKE_READER_INFO_NO,
        );
        let r_ok = make_reader(
            e,
            FAKE_READER_CAN_READ_YES,
            FAKE_READER_READ_OK,
            FAKE_READER_INFO_YES,
        );
        let f_good = make_file(e, FAKE_FILE_GOOD);
        let f_bad = make_file(e, FAKE_FILE_BAD);
        match c.word(0) {
            0 => attach_readers(e, conv, &[r_no]),
            1 => {
                attach_readers(e, conv, &[r_ok]);
                e.register(NI_FILE_GET_FILE, |_, _| 0u32.into_ret());
            }
            2 => {
                attach_readers(e, conv, &[r_ok]);
                e.register_double(NI_FILE_GET_FILE, move |_, _| f_bad.into_ret());
            }
            3 => {
                attach_readers(e, conv, &[r_fail]);
                e.register_double(NI_FILE_GET_FILE, move |_, _| f_good.into_ret());
            }
            _ => {
                attach_readers(e, conv, &[r_no, r_fail, r_ok]);
                e.register_double(NI_FILE_GET_FILE, move |_, _| f_good.into_ret());
            }
        }
        let name = e.mem.alloc(16);
        e.mem.set_cstr(name, b"a.dds");
        vec![conv, name, 1, 2, 3, 4, 5]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_7d10,
        dev_image_converter::read_image_file(Ptr, u32, u32, u32) -> u32
    ))
    .family(&NIMAIN)
    .goes_by_address(&[
        NI_FILE_GET_FILE,
        NI_FILENAME_CONSTRUCT,
        PATH_STANDARDIZE,
        CRT_STRCPY_S,
    ])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, c| {
        setup_world(e);
        let conv = e.mem.alloc(0xa00);
        let r_no = make_reader(
            e,
            FAKE_READER_CAN_READ_NO,
            FAKE_READER_READ_NONE,
            FAKE_READER_INFO_NO,
        );
        let r_none = make_reader(
            e,
            FAKE_READER_CAN_READ_YES,
            FAKE_READER_READ_NONE,
            FAKE_READER_INFO_NO,
        );
        let r_ok = make_reader(
            e,
            FAKE_READER_CAN_READ_YES,
            FAKE_READER_READ_OK,
            FAKE_READER_INFO_YES,
        );
        let f_good = make_file(e, FAKE_FILE_GOOD);
        let f_bad = make_file(e, FAKE_FILE_BAD);
        let given = match c.word(0) {
            0 => {
                attach_readers(e, conv, &[r_no]);
                f_good
            }
            1 => {
                attach_readers(e, conv, &[r_ok]);
                e.register(NI_FILE_GET_FILE, |_, _| 0u32.into_ret());
                0
            }
            2 => {
                attach_readers(e, conv, &[r_ok]);
                f_bad
            }
            3 => {
                attach_readers(e, conv, &[r_none, r_ok]);
                e.register_double(NI_FILE_GET_FILE, move |_, _| f_good.into_ret());
                0
            }
            4 => {
                attach_readers(e, conv, &[r_none]);
                f_good
            }
            _ => {
                attach_readers(e, conv, &[r_ok]);
                f_good
            }
        };
        let name = e.mem.alloc(16);
        e.mem.set_cstr(name, b"b.dds");
        vec![conv, name, 0x11, given]
    })
    .run()
    .assert_same();
}

#[test]
fn can_convert_and_platform_selection() {
    Diff::new(entry!(
        0x00a7_7e40,
        dev_image_converter::can_convert_pixel_data(Ptr, u32, u32) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[FORMAT_EQUALS])
    .inputs(&[Input::Of(&[
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14,
    ])])
    .goes_by_address(&[0x00a6_2230, 0x00a7_65c0])
    .setup(|e, c| {
        setup_world(e);
        let src = e.mem.alloc(0x44);
        let dst = e.mem.alloc(0x44);
        e.mem.set_u8(src, 1);
        e.mem.set_u8(dst, 1);
        e.mem.set_u8(dst + 1, 0x20);
        set_format_masks(
            e,
            dst,
            [0xff, 0xff00, 0x00ff_0000, 0xff00_0000],
            [0, 8, 16, 24],
            [8, 8, 8, 8],
        );
        match c.word(0) {
            0 => return vec![e.mem.alloc(0x10), src, src],
            1 => e.mem.set_u8(src, 0),
            2 => e.mem.set_u32(dst + 4, 5),
            3 => {
                e.mem.set_u8(dst + 1, 0x18);
                set_format_masks(e, dst, [0x0f, 0xff00, 0, 0], [0, 8, 0, 0], [4, 8, 0, 0]);
            }
            4 => {
                e.mem.set_u32(src + 0x40, e.mem.u32(FORMAT_PAL4 + 0x40));
                e.mem.set_u32(dst + 4, 0);
                e.mem.set_u8(dst + 1, 0x18);
            }
            5 => {
                e.mem.set_u32(src + 0x40, e.mem.u32(FORMAT_PALA4 + 0x40));
                e.mem.set_u32(dst + 4, 2);
                e.mem.set_u32(dst + 0x40, e.mem.u32(FORMAT_PAL4 + 0x40));
            }
            6 => {
                e.mem.set_u32(src + 0x40, e.mem.u32(FORMAT_PAL8 + 0x40));
                e.mem.set_u32(dst + 4, 1);
                e.mem.set_u8(dst + 1, 0x10);
            }
            7 => {
                e.mem.set_u32(src + 0x40, e.mem.u32(FORMAT_PALA8 + 0x40));
                e.mem.set_u32(dst + 4, 3);
                e.mem.set_u32(dst + 0x40, e.mem.u32(FORMAT_PAL8 + 0x40));
            }
            8 => {
                e.mem.set_u32(src + 0x40, e.mem.u32(FORMAT_RGB24 + 0x40));
                e.mem.set_u32(dst + 4, 8);
            }
            9 => {
                e.mem.set_u32(src + 4, 4);
                e.mem.set_u32(dst + 4, 1);
            }
            10 => {
                e.mem.set_u32(src + 0x40, e.mem.u32(FORMAT_BUMP16 + 0x40));
                e.mem.set_u32(dst + 4, 9);
            }
            11 => {
                e.mem
                    .set_u32(src + 0x40, e.mem.u32(FORMAT_BUMPLUMA32 + 0x40));
                e.mem.set_u32(dst + 4, 0);
            }
            12 => {
                e.mem.set_u32(src + 0x40, e.mem.u32(FORMAT_RGBA16 + 0x40));
                e.mem.set_u8(dst + 1, 0x10);
            }
            13 => {
                e.mem.set_u32(src + 0x40, e.mem.u32(FORMAT_BGRA16 + 0x40));
                e.mem.set_u8(dst + 1, 0x20);
            }
            _ => {
                e.mem.set_u32(src + 0x40, 999);
            }
        }
        vec![e.mem.alloc(0x10), src, dst]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_8630,
        dev_image_converter::find_closest_pixel_format(Ptr, u32, u32, u32, u32) -> u32
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Of(&[0, 1, 2, 4, 5, 6, 9])])
    .setup(|e, c| {
        setup_world(e);
        let vt = e.mem.alloc(0x58);
        e.mem.set_u32(vt + 0x48, FAKE_CONV_DX9);
        e.mem.set_u32(vt + 0x4c, FAKE_CONV_XENON);
        e.mem.set_u32(vt + 0x50, FAKE_CONV_PS3);
        let conv = e.mem.alloc(0x10);
        e.mem.set_u32(conv, vt);
        let req = e.mem.alloc(0x10);
        let fmt = e.mem.alloc(0x44);
        let mode = c.word(0);
        let platform = if mode == 1 { 0 } else { mode };
        if mode == 0 {
            e.mem.set_u32(req, 4);
            e.mem.set_u32(fmt + 4, 2);
        } else if mode == 1 {
            e.mem.set_u32(req, 1);
        }
        vec![conv, platform, req, 0, fmt]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_86e0,
        dev_image_converter::find_closest_pixel_format_dx9(Ptr, u32, u32, u32) -> u32
    ))
    .family(&NIMAIN)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 0x0a, 0x0b, 0x0c, 0x0e, 0x10]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1, 2, 3, 4]),
    ])
    .setup(|e, c| {
        setup_world(e);
        let req = e.mem.alloc(0x10);
        e.mem.set_u32(req, c.word(0));
        e.mem.set_u32(req + 4, c.word(1));
        let fmt = e.mem.alloc(0x44);
        match c.word(2) {
            0 => {
                e.mem.set_u32(fmt + 4, 4);
            }
            1 => {
                e.mem.set_u32(fmt + 4, 0);
                e.mem.set_u8(fmt + 1, 0x10);
                set_format_masks(e, fmt, [0, 0, 0, 0], [0, 0, 0, 0], [5, 5, 5, 1]);
            }
            2 => {
                e.mem.set_u32(fmt + 4, 0);
                e.mem.set_u8(fmt + 1, 0x10);
            }
            3 => {
                e.mem.set_u32(fmt + 4, 1);
                e.mem.set_u8(fmt + 1, 0x20);
            }
            _ => {
                e.mem.set_u32(fmt + 4, 0);
                e.mem.set_u8(fmt + 1, 0x18);
            }
        }
        vec![e.mem.alloc(0x10), req, 0, fmt]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_8910,
        dev_image_converter::find_closest_pixel_format_xenon(Ptr, u32, u32, u32) -> u32
    ))
    .family(&NIMAIN)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 0x0d, 0x0e, 0x10]),
        Input::Flag,
        Input::Of(&[0, 1, 2, 3, 4]),
    ])
    .setup(|e, c| {
        setup_world(e);
        let req = e.mem.alloc(0x10);
        e.mem.set_u32(req, c.word(0));
        let alpha_fmt = e.mem.alloc(0x44);
        if c.word(1) == 1 {
            e.mem.set_u32(alpha_fmt + 4, 5);
        }
        let fmt = e.mem.alloc(0x44);
        match c.word(2) {
            0 => e.mem.set_u32(fmt + 4, 6),
            1 => e.mem.set_u8(fmt + 1, 0x10),
            2 => e.mem.set_u8(fmt + 1, 0x40),
            3 => e.mem.set_u8(fmt + 1, 0x80),
            _ => e.mem.set_u8(fmt + 1, 0x20),
        }
        vec![e.mem.alloc(0x10), req, alpha_fmt, fmt]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_8a50,
        dev_image_converter::find_closest_pixel_format_ps3(Ptr, u32, u32, u32) -> u32
    ))
    .family(&NIMAIN)
    .inputs(&[
        Input::Of(&[0, 1, 3, 5, 6, 0x0c, 0x0e, 0x10]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1, 2, 3]),
    ])
    .setup(|e, c| {
        setup_world(e);
        let req = e.mem.alloc(0x10);
        e.mem.set_u32(req, c.word(0));
        e.mem.set_u32(req + 4, c.word(1));
        let alpha_fmt = e.mem.alloc(0x44);
        if c.word(1) & 1 != 0 {
            e.mem.set_u32(alpha_fmt + 4, 3);
        }
        let fmt = e.mem.alloc(0x44);
        match c.word(2) {
            0 => e.mem.set_u32(fmt + 4, 5),
            1 => {
                e.mem.set_u8(fmt + 1, 0x10);
                set_format_masks(e, fmt, [0, 0, 0, 0], [0, 0, 0, 0], [4, 4, 4, 4]);
            }
            2 => e.mem.set_u8(fmt + 1, 0x10),
            _ => e.mem.set_u8(fmt + 1, 0x20),
        }
        vec![e.mem.alloc(0x10), req, alpha_fmt, fmt]
    })
    .run()
    .assert_same();
}

#[test]
fn mipmaps_bump_maps_and_platform_conversion() {
    Diff::new(entry!(
        0x00a7_8090,
        dev_image_converter::generate_mipmap_levels(Ptr, u32, u32) -> u32
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC, NI_NEW, CRT_MEMCPY, FORMAT_EQUALS, 0x00b6_6f20])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, c| {
        setup_world(e);
        let mode = c.word(0);
        let vt = e.mem.alloc(0x40);
        e.register_double(FAKE_CONV_NON_ALPHA, move |_, _| {
            u32::from(mode == 1 || mode == 4).into_ret()
        });
        e.register_double(FAKE_CONV_ALPHA, move |_, _| {
            u32::from(mode == 2 || mode == 3 || mode == 5).into_ret()
        });
        e.register_double(FAKE_CONV_CONVERT_FMT, move |_, _| {
            u32::from(mode != 5).into_ret()
        });
        e.mem.set_u32(vt + 0x20, FAKE_CONV_ALPHA);
        e.mem.set_u32(vt + 0x24, FAKE_CONV_NON_ALPHA);
        e.mem.set_u32(vt + 0x30, FAKE_CONV_CONVERT_FMT);
        let conv = e.mem.alloc(0x10);
        e.mem.set_u32(conv, vt);
        let (w, h, levels, tag, bpp_bytes) = match mode {
            1 => (4, 4, 3, FORMAT_RGB24, 3),
            2 => (1, 4, 3, FORMAT_RGBA32, 4),
            3 => (4, 1, 3, FORMAT_RGBA32, 4),
            4 => (4, 4, 3, FORMAT_RGB24, 3),
            _ => (2, 2, 2, FORMAT_RGBA32, 4),
        };
        let src = make_pixel_data(e, w, h, 1, (bpp_bytes * 8) as u8, 0, tag);
        let dst = if mode == 4 {
            0
        } else {
            make_pixel_data(e, w, h, levels, (bpp_bytes * 8) as u8, 0, tag)
        };
        vec![conv, src, dst]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_8570,
        dev_image_converter::convert_for_platform(Ptr, u32, u32, Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC, NI_NEW, CRT_MEMCPY, FORMAT_EQUALS, 0x00b6_6f20])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, c| {
        setup_world(e);
        let mode = c.word(0);
        let data = make_pixel_data(e, 2, 2, 1, 32, 1, FORMAT_RGBA32);
        let found = match mode {
            0 => data + 8,
            1 => 0,
            2 => FORMAT_RGBA32,
            _ => FORMAT_RGB24,
        };
        e.register_double(FAKE_CONV_FIND_CLOSEST, move |_, _| found.into_ret());
        e.register_double(FAKE_CONV_CAN_CONVERT, move |_, _| {
            u32::from(mode != 3).into_ret()
        });
        e.register_double(FAKE_CONV_CONVERT_FMT, move |_, _| {
            u32::from(mode == 4).into_ret()
        });
        let vt = e.mem.alloc(0x48);
        e.mem.set_u32(vt + 0x10, FAKE_CONV_CAN_CONVERT);
        e.mem.set_u32(vt + 0x30, FAKE_CONV_CONVERT_FMT);
        e.mem.set_u32(vt + 0x3c, FAKE_CONV_FIND_CLOSEST);
        let conv = e.mem.alloc(0x10);
        e.mem.set_u32(conv, vt);
        vec![conv, 6, 0, data, 0]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_8be0,
        dev_image_converter::generate_bump_map(Ptr, Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC, NI_NEW, CRT_MEMCPY, FORMAT_EQUALS, 0x00b6_6f20])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        setup_world(e);
        let (src, fmt) = match c.word(0) {
            0 => (
                make_pixel_data(e, 3, 2, 2, 32, 1, FORMAT_RGBA32),
                FORMAT_BUMPLUMA32,
            ),
            1 => (
                make_pixel_data(e, 2, 3, 1, 24, 0, FORMAT_RGB24),
                FORMAT_BUMPLUMA32,
            ),
            2 => (
                make_pixel_data(e, 2, 2, 1, 24, 0, FORMAT_RGB24),
                FORMAT_BUMP16,
            ),
            3 => (
                make_pixel_data(e, 1, 1, 1, 24, 0, FORMAT_RGB24),
                FORMAT_BUMP16,
            ),
            _ => (
                make_pixel_data(e, 2, 2, 1, 16, 0, FORMAT_RGBA16),
                FORMAT_BUMP16,
            ),
        };
        vec![e.mem.alloc(0x10), src, fmt]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_ae60,
        dev_image_converter::generate_mipmap_pyramid_from_files(Ptr, u32, u32, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_POINTER_ASSIGN, NI_ALLOC, NI_NEW, CRT_MEMCPY, 0x00b6_6f20])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .setup(|e, c| {
        setup_world(e);
        let mode = c.word(0);
        let vt = e.mem.alloc(0x20);
        e.register_double(FAKE_CONV_READ_INFO, move |e, a| {
            if mode == 1 {
                return 0u32.into_ret();
            }
            // args: (this, name, format, byte_ptr, width_ptr, height_ptr, faces_ptr)
            e.mem.set_u32(a[2] + 4, if mode == 6 { 2 } else { 1 });
            e.mem.set_u8(a[2] + 1, 32);
            e.mem.set_u32(a[4], 4);
            e.mem.set_u32(a[5], 4);
            e.mem.set_u32(a[6], if mode == 2 { 6 } else { 1 });
            1u32.into_ret()
        });
        let img0 = make_pixel_data(e, 4, 4, 1, 32, 1, FORMAT_RGBA32);
        let img1 = make_pixel_data(e, 2, 2, 1, 32, 1, FORMAT_RGBA32);
        let img_bad = make_pixel_data(e, 1, 1, 1, 32, 1, FORMAT_RGBA32);
        let value = make_palette(e, 4);
        e.mem.set_u32(img0 + 0x4c, value);
        e.register_double(FAKE_CONV_READ_FILE, move |_, _| match mode {
            4 => 0u32.into_ret(),
            5 => img_bad.into_ret(),
            _ => img1.into_ret(),
        });
        e.mem.set_u32(vt + 8, FAKE_CONV_READ_INFO);
        e.mem.set_u32(vt + 0x0c, FAKE_CONV_READ_FILE);
        let conv = e.mem.alloc(0x10);
        e.mem.set_u32(conv, vt);
        let names = e.mem.alloc(8);
        let n0 = e.mem.alloc(8);
        let n1 = e.mem.alloc(8);
        e.mem.set_cstr(n0, b"m0");
        e.mem.set_cstr(n1, b"m1");
        if mode != 0 {
            e.mem.set_u32(names, n0);
        }
        if mode != 3 {
            e.mem.set_u32(names + 4, n1);
        }
        let given = if mode == 6 || mode == 5 { img0 } else { 0 };
        vec![conv, names, 2, given]
    })
    .run()
    .assert_same();
}

#[test]
fn convert_pixel_data_and_format() {
    Diff::new(entry!(
        0x00a7_a280,
        dev_image_converter::convert_pixel_data(Ptr, u32, u32, u32, u32) -> u32
    ))
    .family(&NIMAIN)
    .goes_by_address(&[
        NI_POINTER_ASSIGN,
        NI_ALLOC,
        NI_NEW,
        CRT_MEMCPY,
        FORMAT_EQUALS,
        0x00b6_6f20,
    ])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, c| {
        setup_world(e);
        let mode = c.word(0);
        let vt = e.mem.alloc(0x40);
        e.register(FAKE_CONV_ALPHA, |_, _| 1u32.into_ret());
        e.register(FAKE_CONV_NON_ALPHA, |_, _| 0u32.into_ret());
        e.register_double(FAKE_CONV_CONVERT_FMT, move |_, _| {
            u32::from(mode != 5).into_ret()
        });
        let pal_copy = make_pixel_data(e, 2, 2, 1, 8, 8, FORMAT_PAL8);
        e.register_double(FAKE_CONV_PALETTIZE, move |_, _| pal_copy.into_ret());
        e.mem.set_u32(vt + 0x20, FAKE_CONV_ALPHA);
        e.mem.set_u32(vt + 0x24, FAKE_CONV_NON_ALPHA);
        e.mem.set_u32(vt + 0x30, FAKE_CONV_CONVERT_FMT);
        e.mem.set_u32(vt + 0x34, FAKE_CONV_PALETTIZE);
        let conv = e.mem.alloc(0xa00);
        e.mem.set_u32(conv, vt);
        let src = make_pixel_data(e, 2, 2, 1, 32, 1, FORMAT_RGBA32);
        let fmt = e.mem.alloc(0x44);
        e.mem.set_u8(fmt, if mode == 0 { 0 } else { 1 });
        e.mem.set_u8(fmt + 1, 32);
        e.mem.set_u32(fmt + 4, if mode == 4 { 8 } else { 1 });
        e.mem.set_u32(fmt + 0x40, e.mem.u32(FORMAT_RGBA32 + 0x40));
        let (dst, mip) = match mode {
            1 => (src, 0),
            2 => (make_pixel_data(e, 2, 2, 2, 32, 1, FORMAT_RGBA32), 1),
            3 => (0, 1),
            4 => (0, 0),
            _ => (0, 0),
        };
        vec![conv, src, fmt, dst, mip]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_a4f0,
        dev_image_converter::convert_pixel_data_format(Ptr, u32, u32, u32) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[
        NI_NEW,
        CRT_MEMCPY,
        NI_ALLOC,
        NI_FREE,
        FORMAT_EQUALS,
        0x00b6_6f20,
    ])
    .inputs(&[Input::Of(&[
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17,
    ])])
    .goes_by_address(&[0x00a6_2230])
    .setup(|e, c| {
        setup_world(e);
        let mode = c.word(0);
        let mut src = make_pixel_data(e, 2, 2, 2, 32, 1, FORMAT_RGBA32);
        let mut dst = make_pixel_data(e, 2, 2, 2, 32, 1, FORMAT_RGBA32);
        let mut level = u32::MAX;
        set_format_masks(
            e,
            dst + 8,
            [0xff, 0xff00, 0x00ff_0000, 0xff00_0000],
            [0, 8, 16, 24],
            [8, 8, 8, 8],
        );
        set_format_masks(
            e,
            src + 8,
            [0xff, 0xff00, 0x00ff_0000, 0xff00_0000],
            [0, 8, 16, 24],
            [8, 8, 8, 8],
        );
        match mode {
            0 => {
                // Equal formats with palette copy.
                let value = make_palette(e, 4);
                e.mem.set_u32(src + 0x4c, value);
            }
            1 => {
                // Dimension mismatch.
                dst = make_pixel_data(e, 4, 2, 2, 32, 1, FORMAT_RGBA32);
            }
            2 => {
                // Specific level out of range.
                level = 5;
            }
            3 => {
                // Compressed dst refused.
                e.mem.set_u32(dst + 8 + 0x40, 999);
                e.mem.set_u32(dst + 0x0c, 5);
            }
            4 => {
                // PAL4 -> PALA4 opaque copy.
                src = make_pixel_data(e, 2, 2, 1, 4, 2, FORMAT_PAL4);
                dst = make_pixel_data(e, 2, 2, 1, 4, 3, FORMAT_PALA4);
                let value = make_palette(e, 16);
                e.mem.set_u32(src + 0x4c, value);
            }
            5 => {
                // PALA4 -> PAL4 entries copy.
                src = make_pixel_data(e, 2, 2, 1, 4, 3, FORMAT_PALA4);
                dst = make_pixel_data(e, 2, 2, 1, 4, 2, FORMAT_PAL4);
                let value = make_palette(e, 16);
                e.mem.set_u32(src + 0x4c, value);
            }
            6 => {
                // PAL4 -> 32-bit plain.
                src = make_pixel_data(e, 2, 2, 1, 4, 2, FORMAT_PAL4);
                dst = make_pixel_data(e, 2, 2, 1, 32, 1, 0);
                let value = make_palette(e, 16);
                e.mem.set_u32(src + 0x4c, value);
                set_format_masks(
                    e,
                    dst + 8,
                    [0xff, 0xff00, 0x00ff_0000, 0xff00_0000],
                    [0, 8, 16, 24],
                    [8, 8, 8, 8],
                );
            }
            7 => {
                // PAL8 -> PALA8 opaque copy.
                src = make_pixel_data(e, 2, 2, 1, 8, 2, FORMAT_PAL8);
                dst = make_pixel_data(e, 2, 2, 1, 8, 3, FORMAT_PALA8);
                let value = make_palette(e, 256);
                e.mem.set_u32(src + 0x4c, value);
            }
            8 => {
                // PALA8 -> PAL8 entries copy.
                src = make_pixel_data(e, 2, 2, 1, 8, 3, FORMAT_PALA8);
                dst = make_pixel_data(e, 2, 2, 1, 8, 2, FORMAT_PAL8);
                let value = make_palette(e, 256);
                e.mem.set_u32(src + 0x4c, value);
            }
            9 => {
                // PAL8 -> 16-bit plain.
                src = make_pixel_data(e, 2, 2, 1, 8, 2, FORMAT_PAL8);
                dst = make_pixel_data(e, 2, 2, 1, 16, 0, 0);
                let value = make_palette(e, 256);
                e.mem.set_u32(src + 0x4c, value);
                set_format_masks(
                    e,
                    dst + 8,
                    [0xf800, 0x07e0, 0x001f, 0],
                    [11, 5, 0, 0],
                    [5, 6, 5, 0],
                );
            }
            10 => {
                // RGB24 -> 32-bit plain.
                src = make_pixel_data(e, 2, 2, 1, 24, 0, FORMAT_RGB24);
                dst = make_pixel_data(e, 2, 2, 1, 32, 1, 0);
                set_format_masks(
                    e,
                    dst + 8,
                    [0xff, 0xff00, 0x00ff_0000, 0xff00_0000],
                    [0, 8, 16, 24],
                    [8, 8, 8, 8],
                );
            }
            11 => {
                // RGBA32 -> 16-bit plain.
                src = make_pixel_data(e, 2, 2, 1, 32, 1, FORMAT_RGBA32);
                dst = make_pixel_data(e, 2, 2, 1, 16, 1, 0);
                set_format_masks(
                    e,
                    dst + 8,
                    [0x0f00, 0x00f0, 0x000f, 0xf000],
                    [8, 4, 0, 12],
                    [4, 4, 4, 4],
                );
            }
            12 => {
                // BUMP16 -> 16-bit bump.
                src = make_pixel_data(e, 2, 2, 1, 16, 8, FORMAT_BUMP16);
                dst = make_pixel_data(e, 2, 2, 1, 16, 8, 0);
                set_format_masks(
                    e,
                    dst + 8,
                    [0x00ff, 0xff00, 0, 0],
                    [0, 8, 0, 0],
                    [8, 8, 0, 0],
                );
            }
            13 => {
                // BUMPLUMA32 -> 32-bit bump.
                src = make_pixel_data(e, 2, 2, 1, 32, 9, FORMAT_BUMPLUMA32);
                dst = make_pixel_data(e, 2, 2, 1, 32, 9, 0);
                set_format_masks(
                    e,
                    dst + 8,
                    [0xff, 0xff00, 0, 0x00ff_0000],
                    [0, 8, 0, 16],
                    [8, 8, 0, 8],
                );
            }
            14 => {
                // RGBA16 -> BGRA16.
                src = make_pixel_data(e, 2, 2, 1, 16, 1, FORMAT_RGBA16);
                dst = make_pixel_data(e, 2, 2, 1, 16, 1, FORMAT_BGRA16);
                set_format_masks(
                    e,
                    src + 8,
                    [0x0f00, 0x00f0, 0x000f, 0xf000],
                    [8, 4, 0, 12],
                    [4, 4, 4, 4],
                );
                set_format_masks(
                    e,
                    dst + 8,
                    [0x000f, 0x00f0, 0x0f00, 0xf000],
                    [0, 4, 8, 12],
                    [4, 4, 4, 4],
                );
            }
            15 => {
                // BGRA16 -> RGBA16.
                src = make_pixel_data(e, 2, 2, 1, 16, 1, FORMAT_BGRA16);
                dst = make_pixel_data(e, 2, 2, 1, 16, 1, FORMAT_RGBA16);
                set_format_masks(
                    e,
                    src + 8,
                    [0x000f, 0x00f0, 0x0f00, 0xf000],
                    [0, 4, 8, 12],
                    [4, 4, 4, 4],
                );
                set_format_masks(
                    e,
                    dst + 8,
                    [0x0f00, 0x00f0, 0x000f, 0xf000],
                    [8, 4, 0, 12],
                    [4, 4, 4, 4],
                );
            }
            16 => {
                // Generic 32-bit plain -> RGBA32.
                src = make_pixel_data(e, 2, 2, 1, 32, 1, 0);
                dst = make_pixel_data(e, 2, 2, 1, 32, 1, FORMAT_RGBA32);
                set_format_masks(
                    e,
                    src + 8,
                    [0xff, 0xff00, 0x00ff_0000, 0xff00_0000],
                    [0, 8, 16, 24],
                    [8, 8, 8, 8],
                );
            }
            _ => {
                // Generic 16-bit plain -> RGB24.
                src = make_pixel_data(e, 2, 2, 1, 16, 0, 0);
                dst = make_pixel_data(e, 2, 2, 1, 24, 0, FORMAT_RGB24);
                set_format_masks(
                    e,
                    src + 8,
                    [0xf800, 0x07e0, 0x001f, 0],
                    [11, 5, 0, 0],
                    [5, 6, 5, 0],
                );
                set_format_masks(
                    e,
                    dst + 8,
                    [0xff, 0xff00, 0x00ff_0000, 0],
                    [0, 8, 16, 0],
                    [8, 8, 8, 0],
                );
            }
        }
        vec![e.mem.alloc(0x10), dst, src, level]
    })
    .run()
    .assert_same();
}

#[test]
fn row_converters_plain_and_bump() {
    let run_converter = |diff: Diff, gba: &[u32]| {
        diff.family(&NIMAIN)
            .goes_by_address(gba)
            .inputs(&[Input::Of(&[0, 1, 2])])
            .setup(|e, c| {
                setup_world(e);
                let (w, h) = (3u32, 2u32);
                let src = e.mem.alloc(w * h * 4);
                for i in 0..(w * h * 4) {
                    e.mem.set_u8(src + i, ((i * 37 + 11) & 0xff) as u8);
                }
                let dst = e.mem.alloc(w * h * 4);
                let pal = make_palette(e, 256);
                let (r_mask, g_mask) = match c.word(0) {
                    0 => (0x0000_00ff, 0x0000_ff00),
                    1 => (0x00ff_0000, 0x0000_ff00),
                    _ => (0x0000_f800, 0x0000_07e0),
                };
                let dst_bits = make_pixel_bits(
                    e,
                    [r_mask, g_mask, 0x0000_001f, 0xf000],
                    [0, 8, 16, 12],
                    [0, 2, 3, 4],
                );
                let src_bits = make_pixel_bits(
                    e,
                    [r_mask, g_mask, 0x00ff_0000, 0xff00_0000],
                    [0, 8, 16, 24],
                    [0, 0, 0, 0],
                );
                vec![w, h, w * h * 4, dst, pal, dst_bits, src, src_bits]
            })
    };

    Diff::new(entry!(
        0x00a7_6d70,
        dev_image_converter::convert_rgba16_to_bgra16(u32, u32, u32, u32, u32, u32, u32, u32)
    ))
    .with(|d| run_converter(d, &[]))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a7_6e90,
        dev_image_converter::convert_bgra16_to_rgba16(u32, u32, u32, u32, u32, u32, u32, u32)
    ))
    .with(|d| run_converter(d, &[]))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a7_6ea0,
        dev_image_converter::convert_rgb24_to_16(u32, u32, u32, u32, u32, u32, u32, u32)
    ))
    .with(|d| run_converter(d, &[]))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a7_6f80,
        dev_image_converter::convert_rgb24_to_32(u32, u32, u32, u32, u32, u32, u32, u32)
    ))
    .with(|d| run_converter(d, &[]))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a7_7040,
        dev_image_converter::convert_rgba32_to_16(u32, u32, u32, u32, u32, u32, u32, u32)
    ))
    .with(|d| run_converter(d, &[]))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a7_7110,
        dev_image_converter::convert_rgba32_to_24(u32, u32, u32, u32, u32, u32, u32, u32)
    ))
    .with(|d| run_converter(d, &[]))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a7_71d0,
        dev_image_converter::convert_rgba32_to_32(u32, u32, u32, u32, u32, u32, u32, u32)
    ))
    .with(|d| run_converter(d, &[]))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a7_72b0,
        dev_image_converter::convert_16_to_rgb24(u32, u32, u32, u32, u32, u32, u32, u32)
    ))
    .with(|d| run_converter(d, &[]))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a7_7330,
        dev_image_converter::convert_16a_to_rgba32(u32, u32, u32, u32, u32, u32, u32, u32)
    ))
    .with(|d| run_converter(d, &[]))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a7_73d0,
        dev_image_converter::convert_16_to_rgba32(u32, u32, u32, u32, u32, u32, u32, u32)
    ))
    .with(|d| run_converter(d, &[]))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a7_7460,
        dev_image_converter::convert_24_to_rgba32(u32, u32, u32, u32, u32, u32, u32, u32)
    ))
    .with(|d| run_converter(d, &[]))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a7_7510,
        dev_image_converter::convert_32_to_rgb24(u32, u32, u32, u32, u32, u32, u32, u32)
    ))
    .with(|d| run_converter(d, &[]))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a7_7590,
        dev_image_converter::convert_32a_to_rgba32(u32, u32, u32, u32, u32, u32, u32, u32)
    ))
    .with(|d| run_converter(d, &[]))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a7_7630,
        dev_image_converter::convert_32_to_rgba32(u32, u32, u32, u32, u32, u32, u32, u32)
    ))
    .with(|d| run_converter(d, &[]))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a7_76b0,
        dev_image_converter::convert_bumpluma32_to_32(u32, u32, u32, u32, u32, u32, u32, u32)
    ))
    .with(|d| run_converter(d, &[]))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a7_7740,
        dev_image_converter::convert_bumpluma32_to_16(u32, u32, u32, u32, u32, u32, u32, u32)
    ))
    .with(|d| run_converter(d, &[]))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a7_7800,
        dev_image_converter::convert_bump16_to_32(u32, u32, u32, u32, u32, u32, u32, u32)
    ))
    .with(|d| run_converter(d, &[]))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a7_7880,
        dev_image_converter::convert_bump16_to_16(u32, u32, u32, u32, u32, u32, u32, u32)
    ))
    .with(|d| run_converter(d, &[]))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a7_a160,
        dev_image_converter::convert_rgb24_to_24(u32, u32, u32, u32, u32, u32, u32, u32)
    ))
    .with(|d| run_converter(d, &[CRT_MEMCPY]))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a7_a1f0,
        dev_image_converter::convert_24_to_rgb24(u32, u32, u32, u32, u32, u32, u32, u32)
    ))
    .with(|d| run_converter(d, &[CRT_MEMCPY]))
    .run()
    .assert_same();
}

#[test]
fn row_converters_palettized() {
    let run_pal = |diff: Diff, gba: &[u32]| {
        diff.family(&NIMAIN)
            .goes_by_address(gba)
            .inputs(&[Input::Of(&[0, 1, 2])])
            .setup(|e, c| {
                setup_world(e);
                let (w, h) = (4u32, 2u32);
                let src = e.mem.alloc(w * h);
                for i in 0..(w * h) {
                    e.mem.set_u8(src + i, ((i * 23 + 5) & 0xff) as u8);
                }
                let dst = e.mem.alloc(w * h * 4);
                let pal = make_palette(e, 256);
                let (r_mask, g_mask) = match c.word(0) {
                    0 => (0x0000_00ff, 0x0000_ff00),
                    1 => (0x00ff_0000, 0x0000_ff00),
                    _ => (0x0000_f800, 0x0000_07e0),
                };
                let dst_bits = make_pixel_bits(
                    e,
                    [r_mask, g_mask, 0x00ff_0000, 0xff00_0000],
                    [0, 8, 16, 24],
                    [0, 0, 0, 0],
                );
                let src_bits = make_pixel_bits(e, [0; 4], [0; 4], [0; 4]);
                vec![w, h, w * h * 4, dst, pal, dst_bits, src, src_bits]
            })
    };

    Diff::new(entry!(
        0x00a7_8f70,
        dev_image_converter::convert_pal4_to_24(u32, u32, u32, u32, u32, u32, u32, u32)
    ))
    .with(|d| run_pal(d, &[NI_ALLOC, NI_FREE]))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a7_90a0,
        dev_image_converter::convert_pal4_to_32(u32, u32, u32, u32, u32, u32, u32, u32)
    ))
    .with(|d| run_pal(d, &[NI_ALLOC, NI_FREE]))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a7_9310,
        dev_image_converter::convert_pala4_to_32(u32, u32, u32, u32, u32, u32, u32, u32)
    ))
    .with(|d| run_pal(d, &[NI_ALLOC, NI_FREE]))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a7_95d0,
        dev_image_converter::convert_pal8_to_16(u32, u32, u32, u32, u32, u32, u32, u32)
    ))
    .with(|d| run_pal(d, &[]))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a7_98c0,
        dev_image_converter::convert_pal8_to_32(u32, u32, u32, u32, u32, u32, u32, u32)
    ))
    .with(|d| run_pal(d, &[]))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a7_9ae0,
        dev_image_converter::convert_pala8_to_16(u32, u32, u32, u32, u32, u32, u32, u32)
    ))
    .with(|d| run_pal(d, &[]))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a7_9e20,
        dev_image_converter::convert_pal8_to_24(u32, u32, u32, u32, u32, u32, u32, u32)
    ))
    .with(|d| run_pal(d, &[]))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a7_9ef0,
        dev_image_converter::convert_pala8_to_32(u32, u32, u32, u32, u32, u32, u32, u32)
    ))
    .with(|d| run_pal(d, &[]))
    .run()
    .assert_same();
}
