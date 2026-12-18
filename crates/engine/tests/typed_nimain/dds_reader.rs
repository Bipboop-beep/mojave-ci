//! Differential tests for `NiDDSReader` (`gamebryo-024`, 9 functions).

use super::math_world::object_world;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::nimain::{dds_reader, NIMAIN};
use std::cell::Cell;
use std::rc::Rc;

const NI_STRICMP: u32 = 0x00aa_1360;
const NI_NEW: u32 = 0x00aa_13e0;
const STREAM_READ_WORD: u32 = 0x00a5_75b0;
const FORMAT_COMPONENT_MASK: u32 = 0x00a6_2190;
const FORMAT_COMPONENT_SHIFT: u32 = 0x00a6_2230;
const FORMAT_EQUALS: u32 = 0x00a7_6540;
const FORMAT_DIFFERS: u32 = 0x00a7_65c0;

const FAKE_STREAM_READ: u32 = 0x00ff_6580;
const FAKE_STREAM_ENDIAN: u32 = 0x00ff_6584;
const FAKE_STREAM_SEEK: u32 = 0x00ff_6588;
const FAKE_READ_HEADER: u32 = 0x00ff_658c;

fn setup_dds_world(e: &mut Engine) {
    object_world(e);
    e.map(0x0101_a000, 0x1000);
    e.map(0x010a_2000, 0x1000);
    e.map(0x011a_a000, 0x1000);
    e.mem.set_cstr(0x0101_aa24, b".dds");
    e.mem.set_u32(0x010a_2484, 1);
    for base in [
        0x011a_a2a0u32,
        0x011a_a2e8,
        0x011a_a498,
        0x011a_a4e0,
        0x011a_a528,
        0x011a_a570,
        0x011a_a5b8,
        0x011a_a600,
        0x011a_a648,
        0x011a_a690,
        0x011a_a6d8,
    ] {
        e.mem.set_u32(base, base);
    }
    e.register(NI_NEW, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
    e.register(0x00aa_1070, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
    e.register(0x00ec_44d0, |e, a| {
        for i in 0..a[2] {
            let b = e.mem.u8(a[1] + i);
            e.mem.set_u8(a[0] + i, b);
        }
        a[0].into_ret()
    });
    e.register(FAKE_STREAM_ENDIAN, |_, _| Ret::default());
    e.register(FAKE_STREAM_SEEK, |_, _| Ret::default());
    e.register(FORMAT_COMPONENT_MASK, |e, a| {
        let idx = a[1] as usize;
        if idx < 4 {
            let slot_bits = e.mem.u8(a[0] + 0x1c + 0x0c * a[1]);
            if slot_bits == 0 {
                e.mem.u32(a[0] + 0x0c).into_ret()
            } else {
                [0x00ff_0000u32, 0x0000_ff00, 0x0000_00ff, 0xff00_0000][idx].into_ret()
            }
        } else {
            0u32.into_ret()
        }
    });
    e.register(FORMAT_COMPONENT_SHIFT, |_, a| {
        [16u32, 8, 0, 24]
            .get(a[1] as usize)
            .copied()
            .unwrap_or(0)
            .into_ret()
    });
}

fn make_binary_stream(e: &mut Engine) -> u32 {
    let vt = e.mem.alloc(0x20);
    e.mem.set_u32(vt + 0x10, FAKE_STREAM_ENDIAN);
    e.mem.set_u32(vt + 0x14, FAKE_STREAM_SEEK);
    let stream = e.mem.alloc(0x10);
    e.mem.set_u32(stream, vt);
    e.mem.set_u32(stream + 8, FAKE_STREAM_READ);
    stream
}

fn make_pixel_data(e: &mut Engine, width: u32, height: u32, byte_size: u32) -> u32 {
    let data = e.mem.alloc(0x74);
    let pixels = e.mem.alloc(byte_size.max(64));
    let widths = e.mem.alloc(4);
    let heights = e.mem.alloc(4);
    let offsets = e.mem.alloc(8);
    e.mem.set_u32(widths, width);
    e.mem.set_u32(heights, height);
    e.mem.set_u32(offsets, 0);
    e.mem.set_u32(offsets + 4, byte_size);
    e.mem.set_u32(data + 0x50, pixels);
    e.mem.set_u32(data + 0x54, widths);
    e.mem.set_u32(data + 0x58, heights);
    e.mem.set_u32(data + 0x5c, offsets);
    e.mem.set_u32(data + 0x60, 1);
    e.mem.set_u32(data + 0x6c, 1);
    data
}

#[test]
fn dds_reader_basic_methods_and_choose_format() {
    Diff::new(entry!(0x00a8_c190, dds_reader::construct(Ptr) -> Ptr))
        .family(&NIMAIN)
        .setup(|e, _| {
            setup_dds_world(e);
            vec![e.mem.alloc(0x160)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a8_c0e0,
        dds_reader::can_read_file(Ptr, u32) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_STRICMP])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_dds_world(e);
        let res = if c.word(0) == 0 { 0i32 } else { 1i32 };
        e.register_double(NI_STRICMP, move |_, _| res.into_ret());
        vec![0, 0x0101_aa24]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_c100,
        dds_reader::masks_supported(Ptr, u32, u32, u32, u32, u32) -> bool
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Of(&[8, 16, 24, 32])])
    .setup(|_, c| vec![0, 0, 0, 0, 0, c.word(0)])
    .run()
    .assert_same();

    Diff::new((0x00a8_c120, dds_reader::choose_format_entry as AbiFn))
        .family(&NIMAIN)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .goes_by_address(&[0x00a6_2190])
        .setup(|e, c| {
            setup_dds_world(e);
            let result = e.mem.alloc(0x44);
            let mut words = vec![0u32, result];
            let (bpp, alpha_mask) = match c.word(0) {
                0 => (0x10u32, 0u32),
                1 => (0x10u32, 0x8000u32),
                2 => (0x18u32, 0u32),
                3 => (0x20u32, 0u32),
                _ => (0x08u32, 0u32),
            };
            words.push(bpp << 8);
            words.push(0);
            words.push(0);
            words.push(alpha_mask);
            words.extend([0; 0x11 - 4]);
            words
        })
        .run()
        .assert_same();
}

#[test]
fn dds_reader_read_header_read_file_and_level_readers() {
    Diff::new(entry!(
        0x00a8_c1e0,
        dds_reader::read_header(Ptr, u32, u32, u32, u32, u32, u32) -> bool
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .goes_by_address(&[0x00a5_75b0])
    .setup(|e, c| {
        setup_dds_world(e);
        let mode = c.word(0);
        let words: Vec<u32> = match mode {
            0 => vec![0xdead_beef],
            1 => vec![
                0x2053_4444,
                0x7c,
                0x1007,
                64,
                128,
                0,
                0,
                3,
                0x20,
                4,
                0x3154_5844,
            ],
            2 => vec![0x4444_5320, 0x7c, 0x1007, 32, 32, 0, 0, 1, 0x20, 0x41, 0],
            _ => vec![0x2053_4444, 0x7c, 0x1007, 16, 16, 0, 0, 1, 0x20, 4, 0x6f],
        };
        let extra: Vec<u32> = match mode {
            1 => vec![0x0040_1008, 0xfe00],
            2 => vec![
                32,
                0x00ff_0000,
                0x0000_ff00,
                0x0000_00ff,
                0xff00_0000,
                0x1000,
                0,
            ],
            _ => vec![0x1000, 0x0020_0000],
        };
        let w_rc = Rc::new(words);
        let w_idx = Rc::new(Cell::new(0usize));
        e.register_double(FAKE_STREAM_READ, move |e, a| {
            let i = w_idx.get();
            w_idx.set(i + 1);
            let v = w_rc.get(i).copied().unwrap_or(0);
            e.mem.set_u32(a[1], v);
            a[2].into_ret()
        });
        let e_rc = Rc::new(extra);
        let e_idx = Rc::new(Cell::new(0usize));
        e.register_double(STREAM_READ_WORD, move |e, a| {
            let i = e_idx.get();
            e_idx.set(i + 1);
            let v = e_rc.get(i).copied().unwrap_or(0);
            e.mem.set_u32(a[1], v);
            Ret::default()
        });
        let this = e.mem.alloc(0x160);
        let stream = make_binary_stream(e);
        vec![
            this,
            stream,
            e.mem.alloc(4),
            e.mem.alloc(4),
            e.mem.alloc(0x44),
            e.mem.alloc(4),
            e.mem.alloc(4),
        ]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_d0d0,
        dds_reader::read_file(Ptr, u32, u32) -> u32
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_NEW, 0x00aa_1070, 0x00ec_44d0, FORMAT_EQUALS])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_dds_world(e);
        let mode = c.word(0);
        e.register_double(FAKE_READ_HEADER, move |e, a| {
            if mode == 0 {
                return 0u32.into_ret();
            }
            e.mem.set_u32(a[2], 2);
            e.mem.set_u32(a[3], 2);
            e.mem.set_u32(a[6], 1);
            e.mem.set_u32(a[0] + 0x104, 2);
            e.mem.set_u32(a[0] + 0x100, 2);
            e.mem.set_u32(a[0] + 0x108, 1);
            e.mem.set_u8(a[0] + 0x111, 0x18);
            1u32.into_ret()
        });
        let eq = u32::from(mode == 1);
        e.register_double(FORMAT_EQUALS, move |_, _| eq.into_ret());
        e.register(FORMAT_DIFFERS, |_, _| 0u32.into_ret());
        e.register(FAKE_STREAM_READ, |_, a| a[2].into_ret());
        let vt = e.mem.alloc(0x14);
        e.mem.set_u32(vt + 0x0c, FAKE_READ_HEADER);
        let this = e.mem.alloc(0x160);
        e.mem.set_u32(this, vt);
        let stream = make_binary_stream(e);
        let given = make_pixel_data(e, 2, 2, 12);
        vec![this, stream, given]
    })
    .goes_by_address(&[0x00a6_2230, 0x00a7_65c0])
    .run()
    .assert_same();

    Diff::new((0x00a8_c6e0, dds_reader::read_24_bit_entry as AbiFn))
        .family(&NIMAIN)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            setup_dds_world(e);
            let diff = c.word(0);
            e.register_double(FORMAT_DIFFERS, move |_, _| diff.into_ret());
            e.register(FAKE_STREAM_READ, |e, a| {
                e.mem.set_u8(a[1], 0x11);
                e.mem.set_u8(a[1] + 1, 0x22);
                e.mem.set_u8(a[1] + 2, 0x33);
                a[2].into_ret()
            });
            let stream = make_binary_stream(e);
            let data = make_pixel_data(e, 1, 1, 3);
            let mut words = vec![stream, data];
            let mut fmt = [0u32; 17];
            fmt[5] = 0;
            fmt[7] = 5;
            fmt[8] = 1;
            fmt[10] = 6;
            fmt[11] = 2;
            fmt[13] = 5;
            fmt[14] = 3;
            fmt[16] = 1;
            words.extend(fmt);
            words.extend([0u32; 17]);
            words.extend([0u32, 0, 0]);
            words
        })
        .goes_by_address(&[0x00a6_2230, 0x00a7_65c0])
        .run()
        .assert_same();

    Diff::new((0x00a8_c7a0, dds_reader::read_32_bit_entry as AbiFn))
        .family(&NIMAIN)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            setup_dds_world(e);
            let diff = u32::from(c.word(0) != 0);
            e.register_double(FORMAT_DIFFERS, move |_, _| diff.into_ret());
            e.register(FAKE_STREAM_READ, |e, a| {
                e.mem.set_u32(a[1], 0x8011_2233);
                a[2].into_ret()
            });
            let stream = make_binary_stream(e);
            let data = make_pixel_data(e, 1, 1, 4);
            let mut words = vec![stream, data];
            let mut fmt = [0u32; 17];
            fmt[5] = 0;
            fmt[7] = 8;
            fmt[8] = 1;
            fmt[10] = 8;
            fmt[11] = 2;
            fmt[13] = 8;
            fmt[14] = 3;
            fmt[16] = if c.word(0) == 2 { 8 } else { 0 };
            words.extend(fmt);
            words.extend([0u32; 17]);
            words.extend([0u32, 0, 0]);
            words
        })
        .goes_by_address(&[0x00a6_2230, 0x00a7_65c0])
        .run()
        .assert_same();

    Diff::new((0x00a8_cc40, dds_reader::read_16_bit_entry as AbiFn))
        .family(&NIMAIN)
        .goes_by_address(&[FORMAT_EQUALS])
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            setup_dds_world(e);
            let mode = c.word(0);
            e.register(FORMAT_COMPONENT_MASK, |_, a| {
                [0xf800u32, 0x07e0, 0x001f, 0x0001]
                    .get(a[1] as usize)
                    .copied()
                    .unwrap_or(0)
                    .into_ret()
            });
            e.register(FORMAT_COMPONENT_SHIFT, |_, a| {
                [11u32, 5, 0, 0]
                    .get(a[1] as usize)
                    .copied()
                    .unwrap_or(0)
                    .into_ret()
            });
            e.register_double(FORMAT_EQUALS, move |_, a| {
                let target = if mode == 1 {
                    0x011a_a2a0
                } else if mode == 2 {
                    0x011a_a2e8
                } else {
                    0
                };
                u32::from(a[1] == target).into_ret()
            });
            e.register(FAKE_STREAM_READ, |e, a| {
                e.mem.set_u16(a[1], 0xf81f);
                a[2].into_ret()
            });
            let stream = make_binary_stream(e);
            let data = make_pixel_data(e, 1, 1, 4);
            let mut words = vec![stream, data];
            let mut fmt = [0u32; 17];
            fmt[5] = 0;
            fmt[7] = 5;
            fmt[8] = 1;
            fmt[10] = 6;
            fmt[11] = 2;
            fmt[13] = 5;
            fmt[14] = 3;
            fmt[16] = 1;
            words.extend(fmt);
            words.extend([0u32; 17]);
            words.extend([0u32, 0, 0]);
            words
        })
        .goes_by_address(&[0x00a6_2230])
        .run()
        .assert_same();
}
