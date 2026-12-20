//! Differential tests for `d3d_shader_declaration` (23) and `d3d_shader_interface` (22) —
//! 45 functions of `gamebryo-055`.

use super::d3d_shaders_core::{setup_base, OBJ_SLOT_BASE, OBJ_VT};
use super::ROUNDING_BY_THREAD;
use crate::configure::Configure;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::{entry, Engine};
use engine_typed::crt::CRT;
use engine_typed::nimain::NIMAIN;
use engine_typed::shader::{d3d_shader_declaration, d3d_shader_interface, SHADER};

fn setup_pack_constants(e: &mut Engine) {
    setup_base(e);
    e.map(0x0101_0000, 0x2_0000);
    e.map(0x0109_9000, 0x1000);
    e.mem.set_u32(0x0101_2054, (-1.0f32).to_bits());
    e.mem.set_u32(0x0109_9378, 4_294_967_296.0f32.to_bits());
    for (at, value) in [
        (0x0102_29b8u32, 2f64.powi(-31)),
        (0x0102_29c0, 2f64.powi(-32)),
        (0x0102_9790, 32767.0),
        (0x0102_17d0, 65535.0),
        (0x0102_dfe0, 127.0),
        (0x0101_e568, 255.0),
    ] {
        e.mem.set_u64(at, value.to_bits());
    }
}

#[allow(clippy::too_many_arguments)]
fn make_packer_entry(
    e: &mut Engine,
    kind: u16,
    format: u16,
    count: u16,
    index: u32,
    source: u32,
    size: u32,
    stride: u32,
    per_vertex: u32,
    dst_stride: u32,
    dst: u32,
) -> u32 {
    let entry = e.mem.alloc(0x30);
    e.mem.set_u16(entry, kind);
    e.mem.set_u16(entry + 4, format);
    e.mem.set_u16(entry + 8, count);
    e.mem.set_u32(entry + 0xc, index);
    e.mem.set_u32(entry + 0x10, source);
    e.mem.set_u32(entry + 0x14, size);
    e.mem.set_u32(entry + 0x18, stride);
    e.mem.set_u32(entry + 0x1c, per_vertex);
    e.mem.set_u32(entry + 0x20, dst_stride);
    e.mem.set_u32(entry + 0x2c, dst);
    entry
}

fn make_indices(e: &mut Engine) -> u32 {
    let idx = e.mem.alloc(4);
    e.mem.set_u16(idx, 1);
    e.mem.set_u16(idx + 2, 0);
    idx
}

#[test]
fn declaration_lifecycle_and_trivial_methods() {
    Diff::new(entry!(
        0x00e7_6320,
        d3d_shader_declaration::entry_construct(Ptr) -> Ptr
    ))
    .family(&SHADER)
    .setup(|e, _| {
        let this = e.mem.alloc(0x20);
        e.mem.write(this, &[0xcc; 0x20]);
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_66f0,
        d3d_shader_declaration::get_rtti(Ptr) -> u32
    ))
    .family(&SHADER)
    .setup(|_, _| vec![0x1000])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_8870,
        d3d_shader_declaration::set_constant_data(Ptr, u32, u32, u32) -> bool
    ))
    .family(&SHADER)
    .setup(|_, _| vec![0x1000, 1, 2, 3])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_8bd0,
        d3d_shader_declaration::stream_construct(Ptr) -> Ptr
    ))
    .family(&SHADER)
    .setup(|e, _| {
        let this = e.mem.alloc(0x14);
        e.mem.write(this, &[0xcc; 0x14]);
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_8c60,
        d3d_shader_declaration::initialize(Ptr, Ptr, u32, u32) -> bool
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00aa_1420, 0x0040_1050])
    .inputs(&[Input::Of(&[0, 3, 0x1000_0000]), Input::Of(&[0, 2])])
    .setup(|e, c| {
        setup_base(e);
        e.register(0x00aa_1420, |e, a| {
            if a[0] <= 0x1000 {
                e.mem.alloc(a[0].max(1)).into_ret()
            } else {
                0u32.into_ret()
            }
        });
        e.register(0x0040_1050, |_, a| a[0].into_ret());
        let dev = e.mem.alloc(8);
        e.mem.set_u32(dev, OBJ_VT);
        let renderer = e.mem.alloc(0x900);
        e.mem.set_u32(renderer + 0x288, dev);
        e.mem.set_u32(renderer + 0x8bc, 0x4444);
        let this = e.mem.alloc(0x2c);
        vec![this, renderer, c.word(0), c.word(1)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00e7_8be0, d3d_shader_declaration::destruct(Ptr)))
        .family(&SHADER)
        .goes_by_address(&[0x00aa_1490, 0x00ee_88d0])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            setup_base(e);
            e.register(0x00aa_1490, |_, _| Ret::default());
            e.register(0x00ee_88d0, |_, _| Ret::default());
            let dev = e.mem.alloc(8);
            e.mem.set_u32(dev, OBJ_VT);
            let this = e.mem.alloc(0x2c);
            e.mem.set_u32(this + 8, 0x77);
            e.mem.set_u32(this + 0x10, dev);
            if c.word(0) != 0 {
                let streams = e.mem.alloc(0x20);
                e.mem.set_u32(streams + 8, 0x5100);
                e.mem.set_u32(streams + 0x18, 0x5200);
                e.mem.set_u32(this + 0x20, 2);
                e.mem.set_u32(this + 0x24, streams);
            }
            vec![this]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00e7_a1e0,
        d3d_shader_declaration::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00aa_1460, 0x00aa_1490, 0x00ee_88d0])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        setup_base(e);
        for addr in [0x00aa_1460, 0x00aa_1490, 0x00ee_88d0] {
            e.register(addr, |_, _| Ret::default());
        }
        let dev = e.mem.alloc(8);
        e.mem.set_u32(dev, OBJ_VT);
        let this = e.mem.alloc(0x2c);
        e.mem.set_u32(this + 0x10, dev);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();

    let configure = |diff: Diff| {
        diff.family(&SHADER)
            .goes_by_address(&[0x00aa_10f0])
            .inputs(&[Input::Of(&[0, 1])])
            .setup(|e, c| {
                setup_base(e);
                e.register(0x00aa_10f0, |_, _| Ret::default());
                e.register(0x00aa_4060, |_, _| Ret::default());
                let this = e.mem.alloc(0x10);
                e.mem.set_u32(this + 4, 0x7400);
                vec![this, c.word(0)]
            })
    };
    Diff::new(entry!(
        0x00e7_a5e0,
        d3d_shader_declaration::packer_primitive_array_delete(Ptr, u32) -> Ptr
    ))
    .with(configure)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e7_a610,
        d3d_shader_declaration::packer_array_delete(Ptr, u32) -> Ptr
    ))
    .with(configure)
    .run()
    .assert_same();
}

#[test]
fn declaration_word_and_colour_packers() {
    Diff::new(entry!(
        0x00e7_8880,
        d3d_shader_declaration::pack_word_copy(u32) -> u32
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_pack_constants(e);
        let src = e.mem.alloc(0x10);
        e.mem.set_u32(src, 0x1111_2222);
        e.mem.set_u32(src + 8, 0x3333_4444);
        let out = e.mem.alloc(0x10);
        let idx = if c.word(0) == 2 { make_indices(e) } else { 0 };
        let source = if c.word(0) == 0 { 0 } else { src };
        vec![make_packer_entry(e, 0, 5, 2, idx, source, 4, 8, 4, 8, out)]
    })
    .run()
    .assert_same();

    let configure = |diff: Diff, base: u16| {
        diff.family(&SHADER)
            .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag])
            .setup(move |e, c| {
                setup_pack_constants(e);
                let src = e.mem.alloc(0x10);
                for (i, word) in [
                    0x8123u16, 0x7f45, 0x9906, 0x40ff, 0x1234, 0xfedc, 0xabcd, 0x8001,
                ]
                .iter()
                .enumerate()
                {
                    e.mem
                        .set_u16(src + 2 * u32::try_from(i).unwrap_or(0), *word);
                }
                let out = e.mem.alloc(0x10);
                let idx = if c.word(0) == 2 { make_indices(e) } else { 0 };
                let source = if c.word(0) == 0 { 0 } else { src };
                let fmt = base + if c.word(1) != 0 { 3 } else { 4 };
                vec![make_packer_entry(
                    e, 3, fmt, 2, idx, source, 8, 8, 4, 4, out,
                )]
            })
    };
    Diff::new(entry!(
        0x00e7_8910,
        d3d_shader_declaration::pack_signed_short_colour(u32) -> u32
    ))
    .with(|d| configure(d, 0xcu16))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e7_8a70,
        d3d_shader_declaration::pack_unsigned_short_colour(u32) -> u32
    ))
    .with(|d| configure(d, 0x10u16))
    .run()
    .assert_same();

    let configure = |diff: Diff, base: u16| {
        diff.family(&SHADER)
            .family(&CRT)
            .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag])
            .setup(move |e, c| {
                setup_pack_constants(e);
                let src = e.mem.alloc(8);
                e.mem
                    .write(src, &[0x81, 0x02, 0x83, 0x44, 0x10, 0xfe, 0x7f, 0x80]);
                let out = e.mem.alloc(0x10);
                let idx = if c.word(0) == 2 { make_indices(e) } else { 0 };
                let source = if c.word(0) == 0 { 0 } else { src };
                let fmt = base + if c.word(1) != 0 { 3 } else { 4 };
                vec![make_packer_entry(
                    e, 3, fmt, 2, idx, source, 4, 4, 4, 4, out,
                )]
            })
    };
    Diff::new(entry!(
        0x00e7_9f40,
        d3d_shader_declaration::pack_signed_byte_colour(u32) -> u32
    ))
    .with(|d| configure(d, 0x14u16))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e7_a0a0,
        d3d_shader_declaration::pack_unsigned_byte_colour(u32) -> u32
    ))
    .with(|d| configure(d, 0x18u16))
    .run()
    .assert_same();
}

#[test]
fn declaration_integer_to_float_packers_with_rounding() {
    let configure = |diff: Diff, base: u16, width: u32, words: [u32; 4]| {
        diff.family(&SHADER)
            .family(&CRT)
            .control_words(ROUNDING_BY_THREAD)
            .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[1, 3])])
            .setup(move |e, c| {
                setup_pack_constants(e);
                let src = e.mem.alloc(0x20);
                for (i, &w) in words.iter().enumerate() {
                    let off = 4 * u32::try_from(i).unwrap_or(0);
                    e.mem.set_u32(src + off, w);
                    e.mem.set_u32(src + 0x10 + off, w.wrapping_add(17));
                }
                let out = e.mem.alloc(0x20);
                e.mem.write(out, &[0xaa; 0x20]);
                let idx = if c.word(0) == 2 { make_indices(e) } else { 0 };
                let source = if c.word(0) == 0 { 0 } else { src };
                let kind = u16::try_from(c.word(1)).unwrap_or(3);
                vec![make_packer_entry(
                    e,
                    kind,
                    base + 3,
                    2,
                    idx,
                    source,
                    3 * width,
                    0x10,
                    16,
                    16,
                    out,
                )]
            })
    };
    Diff::new(entry!(
        0x00e7_9160,
        d3d_shader_declaration::pack_signed_int_to_float(u32) -> u32
    ))
    .with(|d| {
        configure(
            d,
            4u16,
            4u32,
            [0x4000_0001u32, 0x8000_0000, 0x8000_0001, 0x7fff_fffe],
        )
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e7_9370,
        d3d_shader_declaration::pack_unsigned_int_to_float(u32) -> u32
    ))
    .with(|d| {
        configure(
            d,
            8u16,
            4u32,
            [0x8000_0001u32, 0x4000_0003, 0xffff_ffff, 0x0000_0007],
        )
    })
    .run()
    .assert_same();

    let configure = |diff: Diff, base: u16| {
        diff.family(&SHADER)
            .family(&CRT)
            .control_words(ROUNDING_BY_THREAD)
            .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[1, 3])])
            .setup(move |e, c| {
                setup_pack_constants(e);
                let src = e.mem.alloc(0x10);
                for (i, &w) in [0x8000u16, 32767, 12345, 65535, 1, 0x8001, 22222, 0]
                    .iter()
                    .enumerate()
                {
                    e.mem.set_u16(src + 2 * u32::try_from(i).unwrap_or(0), w);
                }
                let out = e.mem.alloc(0x20);
                let idx = if c.word(0) == 2 { make_indices(e) } else { 0 };
                let source = if c.word(0) == 0 { 0 } else { src };
                let kind = u16::try_from(c.word(1)).unwrap_or(3);
                vec![make_packer_entry(
                    e,
                    kind,
                    base + 3,
                    2,
                    idx,
                    source,
                    6,
                    8,
                    16,
                    16,
                    out,
                )]
            })
    };
    Diff::new(entry!(
        0x00e7_9540,
        d3d_shader_declaration::pack_signed_short_to_float(u32) -> u32
    ))
    .with(|d| configure(d, 0xcu16))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e7_9760,
        d3d_shader_declaration::pack_unsigned_short_to_float(u32) -> u32
    ))
    .with(|d| configure(d, 0x10u16))
    .run()
    .assert_same();

    let configure = |diff: Diff, base: u16| {
        diff.family(&SHADER)
            .family(&CRT)
            .control_words(ROUNDING_BY_THREAD)
            .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[1, 3])])
            .setup(move |e, c| {
                setup_pack_constants(e);
                let src = e.mem.alloc(8);
                e.mem
                    .write(src, &[0x80, 0x7f, 0x33, 0xff, 0x01, 0xfe, 0x55, 0xaa]);
                let out = e.mem.alloc(0x20);
                let idx = if c.word(0) == 2 { make_indices(e) } else { 0 };
                let source = if c.word(0) == 0 { 0 } else { src };
                let kind = u16::try_from(c.word(1)).unwrap_or(3);
                vec![make_packer_entry(
                    e,
                    kind,
                    base + 3,
                    2,
                    idx,
                    source,
                    3,
                    4,
                    16,
                    16,
                    out,
                )]
            })
    };
    Diff::new(entry!(
        0x00e7_9920,
        d3d_shader_declaration::pack_signed_byte_to_float(u32) -> u32
    ))
    .with(|d| configure(d, 0x14u16))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e7_9b40,
        d3d_shader_declaration::pack_unsigned_byte_to_float(u32) -> u32
    ))
    .with(|d| configure(d, 0x18u16))
    .run()
    .assert_same();
}

#[test]
fn texture_stage_pool_and_utility_extension() {
    Diff::new(entry!(
        0x00e7_eb50,
        d3d_shader_declaration::stage_pool_grow(Ptr, u32)
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00e7_e880])
    .inputs(&[Input::Of(&[0, 2])])
    .setup(|e, c| {
        setup_base(e);
        e.register(0x00aa_3e40, |e, a| e.mem.alloc(a[1]).into_ret());
        e.register(0x00e7_e880, |e, a| {
            e.mem.alloc(0x68 * a[0].max(1)).into_ret()
        });
        e.register(0x00a3_11e0, |e, a| {
            let new = e.mem.alloc(4 * a[1].max(1));
            let count = e.mem.u32(a[0] + 8);
            if count != 0 {
                let data = e.mem.bytes(e.mem.u32(a[0]), 4 * count);
                e.mem.write(new, &data);
            }
            e.mem.set_u32(a[0], new);
            e.mem.set_u32(a[0] + 4, a[1]);
            Ret::default()
        });
        let pool = e.mem.alloc(0x18);
        vec![pool, c.word(0)]
    })
    .goes_by_address(&[0x00a3_11e0])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_edf0,
        d3d_shader_declaration::create_new_stage(Ptr)
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00e7_ecd0, 0x00e7_e880])
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag])
    .setup(|e, c| {
        setup_base(e);
        e.register(0x00aa_3e40, |e, a| e.mem.alloc(a[1]).into_ret());
        e.register(0x00e7_e880, |e, a| {
            e.mem.alloc(0x68 * a[0].max(1)).into_ret()
        });
        e.register(0x00a3_11e0, |e, a| {
            let new = e.mem.alloc(4 * a[1].max(1));
            let count = e.mem.u32(a[0] + 8);
            if count != 0 {
                let data = e.mem.bytes(e.mem.u32(a[0]), 4 * count);
                e.mem.write(new, &data);
            }
            e.mem.set_u32(a[0], new);
            e.mem.set_u32(a[0] + 4, a[1]);
            Ret::default()
        });
        e.register(0x00e7_ecd0, |_, _| Ret::default());
        let pool = e.mem.alloc(0x18);
        let mode = c.word(0);
        let stage = e.mem.alloc(0x70);
        if mode != 0 {
            let elems = e.mem.alloc(8);
            e.mem.set_u32(elems, stage);
            let block = e.mem.alloc(0x70);
            e.mem.set_u32(elems + 4, block);
            e.mem.set_u32(pool, elems);
            e.mem.set_u32(pool + 4, 2);
            e.mem.set_u32(pool + 8, mode);
        }
        e.mem.set_u32(pool + 0x10, 2);
        e.mem.set_u32(0x0126_f6cc, pool);
        let slot = e.mem.alloc(4);
        if c.word(1) != 0 {
            if mode == 1 {
                e.mem.set_u32(slot, stage);
            } else {
                let old = e.mem.alloc(0x70);
                e.mem.set_u32(old + 0x60, 1);
                e.mem.set_u32(slot, old);
            }
        }
        vec![slot]
    })
    .goes_by_address(&[0x00a3_11e0])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_8430,
        d3d_shader_declaration::get_file_extension(u32, u32, u32) -> bool
    ))
    .family(&SHADER)
    .family(&CRT)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        super::crt_thread::install(e);
        let path = e.mem.alloc(0x40);
        if c.word(0) != 0 {
            e.mem.set_cstr(path, b"C:\\shaders\\water.hlsl");
        } else {
            e.mem.set_cstr(path, b"plainfile");
        }
        let buf = e.mem.alloc(0x40);
        vec![path, buf, 0x40]
    })
    .run()
    .assert_same();
}

#[test]
fn shader_interface_methods() {
    Diff::new(entry!(
        0x00b7_9d90,
        d3d_shader_interface::get_is_best_implementation(Ptr) -> u8
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[0, 0x5a])])
    .setup(|e, c| {
        let this = e.mem.alloc(0x24);
        e.mem.set_u8(this + 0x20, c.word(0).to_le_bytes()[0]);
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00b7_9da0,
        d3d_shader_interface::set_is_best_implementation(Ptr, u8)
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[0, 1, 0xff])])
    .setup(|e, c| {
        let this = e.mem.alloc(0x24);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00ee_a540,
        d3d_shader_interface::set_d3d_render_state(Ptr, u32)
    ))
    .family(&SHADER)
    .setup(|e, _| vec![e.mem.alloc(0x24), 0x0e00_1234])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_18c0,
        d3d_shader_interface::get_rtti(Ptr) -> u32
    ))
    .family(&SHADER)
    .setup(|_, _| vec![0x1000])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_18d0,
        d3d_shader_interface::set_d3d_renderer(Ptr, u32)
    ))
    .family(&SHADER)
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, c| {
        setup_base(e);
        let old = e.mem.alloc(8);
        e.mem.set_u32(old, OBJ_VT);
        let dev = e.mem.alloc(8);
        e.mem.set_u32(dev, OBJ_VT);
        let renderer = e.mem.alloc(0x900);
        e.mem.set_u32(renderer + 0x288, dev);
        e.mem.set_u32(renderer + 0x8b8, 0x4444);
        let this = e.mem.alloc(0x24);
        if c.word(0) != 0 {
            e.mem.set_u32(this + 0x14, old);
        }
        vec![this, if c.word(1) != 0 { renderer } else { 0 }]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_1940,
        d3d_shader_interface::initialize_shader_system(u32) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00e7_e8d0, 0x00aa_13e0, 0x00a2_9680])
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag])
    .setup(|e, c| {
        super::program_factory::setup_world(e);
        setup_base(e);
        for addr in [0x00e7_e8d0, 0x00a2_9680] {
            e.register(addr, |_, _| Ret::default());
        }
        let mode = c.word(0);
        e.register_double(0x00aa_13e0, move |e, a| {
            (if mode == 0 { 0 } else { e.mem.alloc(a[0]) }).into_ret()
        });

        let factory = e.mem.alloc(8);
        e.mem.set_u32(factory, OBJ_VT);
        e.mem
            .set_u32(0x0126_fa0c, if c.word(1) != 0 { factory } else { 0 });
        let dev = e.mem.alloc(8);
        e.mem.set_u32(dev, OBJ_VT);
        let renderer = e.mem.alloc(0x900);
        e.mem.set_u32(renderer + 0x288, dev);
        let state = e.mem.alloc(8);
        e.mem.set_u32(state, OBJ_VT);
        e.mem.set_u32(renderer + 0x8b8, state);
        vec![renderer]
    })
    .goes_by_address(&[0x00aa_1070, 0x00ec_61c0])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_19f0,
        d3d_shader_interface::shutdown_shader_system() -> u32
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00aa_0000, 0x00e7_e8d0])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_base(e);
        for addr in [0x00aa_0000, 0x00e7_e8d0] {
            e.register(addr, |_, _| Ret::default());
        }
        let factory = e.mem.alloc(8);
        e.mem.set_u32(factory, OBJ_VT);
        e.mem
            .set_u32(0x0126_fa0c, if c.word(0) != 0 { factory } else { 0 });
        e.mem.set_u32(0x0126_f99c, 9);
        vec![]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00e8_1a50, d3d_shader_interface::destruct(Ptr)))
        .family(&SHADER)
        .goes_by_address(&[0x00a8_f490])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            setup_base(e);
            e.register(0x00a8_f490, |_, _| Ret::default());
            let dev = e.mem.alloc(8);
            e.mem.set_u32(dev, OBJ_VT);
            let this = e.mem.alloc(0x24);
            if c.word(0) != 0 {
                e.mem.set_u32(this + 0x14, dev);
            }
            e.mem.set_u32(this + 0x18, 1);
            e.mem.set_u32(this + 0x1c, 2);
            vec![this]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00e8_1a90,
        d3d_shader_interface::initialize(Ptr) -> u32
    ))
    .family(&SHADER)
    .family(&NIMAIN)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_base(e);
        let dev = e.mem.alloc(8);
        e.mem.set_u32(dev, OBJ_VT);
        let renderer = e.mem.alloc(0x900);
        e.mem.set_u32(renderer + 0x288, dev);
        e.mem.set_u32(renderer + 0x8b8, 0x4444);
        if c.word(0) != 0 {
            e.mem.set_u32(0x011f_4748, renderer);
        }
        vec![e.mem.alloc(0x24)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_1ab0,
        d3d_shader_interface::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00a8_f490, 0x00aa_1460])
    .inputs(&[Input::Of(&[0, 1]), Input::Flag])
    .setup(|e, c| {
        setup_base(e);
        e.register(0x00a8_f490, |_, _| Ret::default());
        e.register(0x00aa_1460, |_, _| Ret::default());
        let dev = e.mem.alloc(8);
        e.mem.set_u32(dev, OBJ_VT);
        let this = e.mem.alloc(0x24);
        if c.word(1) != 0 {
            e.mem.set_u32(this + 0x14, dev);
        }
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn shader_program_and_vertex_shader_methods() {
    Diff::new(entry!(
        0x00a8_f430,
        d3d_shader_interface::program_set_shader_constant_array(Ptr, u32, u32, u32, u32, u32) -> bool
    ))
    .family(&SHADER)
    .setup(|_, _| vec![0x1000, 1, 2, 3, 4, 5])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_9830,
        d3d_shader_interface::program_get_rtti(Ptr) -> u32
    ))
    .family(&SHADER)
    .setup(|_, _| vec![0x1000])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_9760,
        d3d_shader_interface::program_set_d3d_renderer(Ptr, Ptr)
    ))
    .family(&SHADER)
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, c| {
        setup_base(e);
        let old = e.mem.alloc(8);
        e.mem.set_u32(old, OBJ_VT);
        let dev = e.mem.alloc(8);
        e.mem.set_u32(dev, OBJ_VT);
        let renderer = e.mem.alloc(0x900);
        e.mem.set_u32(renderer + 0x288, dev);
        e.mem.set_u32(renderer + 0x8b8, 0x3333);
        let prog = e.mem.alloc(0x2c);
        if c.word(0) != 0 {
            e.mem.set_u32(prog + 0x20, old);
        }
        vec![prog, if c.word(1) != 0 { renderer } else { 0 }]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_97d0,
        d3d_shader_interface::program_construct(Ptr, Ptr, u32) -> Ptr
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[0, 2]), Input::Flag])
    .setup(|e, c| {
        setup_base(e);
        let dev = e.mem.alloc(8);
        e.mem.set_u32(dev, OBJ_VT);
        let renderer = e.mem.alloc(0x900);
        e.mem.set_u32(renderer + 0x288, dev);
        let prog = e.mem.alloc(0x2c);
        e.mem.write(prog, &[0xcc; 0x2c]);
        vec![prog, if c.word(1) != 0 { renderer } else { 0 }, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_9840,
        d3d_shader_interface::program_destruct(Ptr)
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00aa_10f0])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_base(e);
        e.register(0x00aa_10f0, |_, _| Ret::default());
        let dev = e.mem.alloc(8);
        e.mem.set_u32(dev, OBJ_VT);
        let prog = e.mem.alloc(0x2c);
        e.mem.set_u32(prog + 0xc, 0x11);
        e.mem.set_u32(prog + 0x10, 0x22);
        e.mem.set_u32(prog + 0x18, 0x33);
        if c.word(0) != 0 {
            e.mem.set_u32(prog + 0x20, dev);
        }
        vec![prog]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_98a0,
        d3d_shader_interface::program_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00aa_10f0, 0x00aa_1460])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        setup_base(e);
        e.register(0x00aa_10f0, |_, _| Ret::default());
        e.register(0x00aa_1460, |_, _| Ret::default());
        vec![e.mem.alloc(0x2c), c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_9ac0,
        d3d_shader_interface::vertex_shader_destroy_renderer_data(Ptr)
    ))
    .family(&SHADER)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_base(e);

        let vs = e.mem.alloc(0x3c);
        let renderer = e.mem.alloc(0xb80);
        let state = e.mem.alloc(8);
        e.mem.set_u32(state, OBJ_VT);
        e.mem.set_u32(renderer + 0x8b8, state);
        e.mem.set_u32(vs, OBJ_VT);
        e.put_vtable(0x010e_f87c, &[OBJ_SLOT_BASE; 0x24]);
        e.mem.set_u32(vs + 0x24, renderer);
        e.mem.set_u32(vs + 0x34, c.word(0));
        vec![vs]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_9ad0,
        d3d_shader_interface::vertex_shader_recreate_renderer_data(Ptr) -> u32
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, c| super::program_factory::setup_recreate_shader(e, c, 0x84, 0x1c))
    .run()
    .assert_same();

    let configure = |diff: Diff, slot_off: u32| {
        diff.family(&SHADER)
            .inputs(&[Input::Flag])
            .setup(move |e, c| {
                setup_base(e);
                let hr = if c.word(0) != 0 { 0x8000_0005u32 } else { 0 };
                e.register_double(OBJ_SLOT_BASE + slot_off, move |_, _| hr.into_ret());
                let dev = e.mem.alloc(8);
                e.mem.set_u32(dev, OBJ_VT);
                let rs = e.mem.alloc(0x1100);
                e.mem.set_u32(rs + 0x10f8, dev);
                vec![rs, 4, 0x6000, 2, 0xdead]
            })
    };
    Diff::new(entry!(
        0x00e8_9ae0,
        d3d_shader_interface::renderer_set_vs_constant_b(Ptr, u32, u32, u32, u32) -> bool
    ))
    .with(|d| configure(d, 0x188u32))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e8_9b10,
        d3d_shader_interface::renderer_set_vs_constant_f(Ptr, u32, u32, u32, u32) -> bool
    ))
    .with(|d| configure(d, 0x178u32))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e8_9b40,
        d3d_shader_interface::renderer_set_vs_constant_i(Ptr, u32, u32, u32, u32) -> bool
    ))
    .with(|d| configure(d, 0x180u32))
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_9b70,
        d3d_shader_interface::vertex_shader_destruct(Ptr)
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00aa_10f0])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_base(e);
        e.register(0x00aa_10f0, |_, _| Ret::default());
        let vs = e.mem.alloc(0x3c);
        let renderer = e.mem.alloc(0xb80);
        let state = e.mem.alloc(8);
        e.mem.set_u32(state, OBJ_VT);
        e.mem.set_u32(renderer + 0x8b8, state);
        e.mem.set_u32(vs, OBJ_VT);
        e.put_vtable(0x010e_f87c, &[OBJ_SLOT_BASE; 0x24]);
        e.mem.set_u32(vs + 0x24, renderer);
        e.mem.set_u32(vs + 0x34, c.word(0));
        vec![vs]
    })
    .run()
    .assert_same();
}
