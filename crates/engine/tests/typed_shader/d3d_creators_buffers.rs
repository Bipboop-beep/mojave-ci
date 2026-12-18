//! Differential tests for `d3d_program_creators` (12) and `d3d_geometry_buffers` (30) —
//! 42 functions of `gamebryo-055`.

use super::d3d_shaders_core::{setup_base, OBJ_SLOT_BASE, OBJ_VT};
use crate::configure::Configure;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::{entry, Engine};
use engine_typed::crt::CRT;
use engine_typed::shader::{d3d_geometry_buffers, d3d_program_creators, SHADER};

const FILE_ACCESS: u32 = 0x00ff_9000;

fn setup_creator_rig(e: &mut Engine, load_ok: bool, hr: u32) -> (u32, u32) {
    setup_base(e);
    e.map(0x011a_c000, 0x1000);
    let dev = e.mem.alloc(8);
    e.mem.set_u32(dev, OBJ_VT);
    e.mem.set_u32(0x0126_fa28, dev);
    let renderer = e.mem.alloc(0x900);
    e.mem.set_u32(renderer + 0x288, dev);
    e.mem.set_u32(0x0126_fa2c, renderer);
    e.mem.set_u32(0x0126_fa24, 1);
    for slot in [0x16cu32, 0x1a8] {
        e.register_double(OBJ_SLOT_BASE + slot, move |e, a| {
            e.mem.set_u32(a[2], if hr == 0 { 0x0e50_0000 } else { 0 });
            hr.into_ret()
        });
    }
    for loader in [0x24u32, 0x28] {
        let first_out = if loader == 0x24 { 2usize } else { 3 };
        e.register_double(OBJ_SLOT_BASE + loader, move |e, a| {
            e.mem.set_u32(a[first_out], 0x0e40_0000);
            for (i, out) in a[first_out + 1..first_out + 4].iter().enumerate() {
                e.mem.set_u32(*out, 0x80 + u32::try_from(i).unwrap_or(0));
            }
            u32::from(load_ok).into_ret()
        });
    }
    e.register(0x00aa_0020, |_, _| Ret::default());
    e.register(0x00aa_13e0, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
    let creator = e.mem.alloc(0x10);
    e.mem.set_u32(creator, OBJ_VT);
    e.mem.set_u32(creator + 4, 6);
    (creator, dev)
}

fn setup_buffer_data(e: &mut Engine, count: u32, with_group: bool) -> u32 {
    let data = e.mem.alloc(0x54);
    e.mem.set_u32(data, OBJ_VT);
    let chips = e.mem.alloc(4 * count.max(1));
    let strides = e.mem.alloc(4 * count.max(1));
    for i in 0..count {
        e.mem.set_u32(chips + 4 * i, 0x100 + i);
        e.mem.set_u32(strides + 4 * i, 0x10 + 4 * i);
    }
    e.mem.set_u32(data + 0x20, count);
    e.mem.set_u32(data + 0x24, strides);
    e.mem.set_u32(data + 0x28, chips);
    if with_group {
        let group = e.mem.alloc(0x10);
        e.mem.set_u32(group, OBJ_VT);
        e.mem.set_u32(data + 8, group);
    }
    data
}

#[test]
fn program_creators_device_and_asm() {
    Diff::new(entry!(
        0x00e9_8890,
        d3d_program_creators::create_vertex_shader(Ptr, u32, u32, u32, u32, u32, u32) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00aa_0020])
    .inputs(&[Input::Of(&[0, 0x8000_4005])])
    .setup(|e, c| {
        let (creator, _) = setup_creator_rig(e, true, c.word(0));
        vec![creator, 0x1000, 1, 2, 3, 4, 5]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_88d0,
        d3d_program_creators::create_pixel_shader(Ptr, u32) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00aa_0020])
    .inputs(&[Input::Of(&[0, 0x8876_086c])])
    .setup(|e, c| {
        let (creator, _) = setup_creator_rig(e, true, c.word(0));
        vec![creator, 0x2000]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_78d0,
        d3d_program_creators::asm_recreate_vertex_shader(Ptr, u32) -> bool
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00aa_0020])
    .inputs(&[Input::Flag, Input::Of(&[0, 0x8000_4005])])
    .setup(|e, c| {
        let (creator, _) = setup_creator_rig(e, true, c.word(1));
        let has_code = c.word(0) != 0;
        e.register_double(OBJ_SLOT_BASE + 0x64, move |_, _| {
            (if has_code { 0x4000u32 } else { 0 }).into_ret()
        });
        e.register(OBJ_SLOT_BASE + 0x8c, |_, _| 0x4100u32.into_ret());
        e.register(OBJ_SLOT_BASE + 0x7c, |_, _| 3u32.into_ret());
        let sh = e.mem.alloc(0x3c);
        e.mem.set_u32(sh, OBJ_VT);
        vec![creator, sh]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_7940,
        d3d_program_creators::asm_recreate_pixel_shader(Ptr, u32) -> bool
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00aa_0020])
    .inputs(&[Input::Flag, Input::Of(&[0, 0x8000_4005])])
    .setup(|e, c| {
        let (creator, _) = setup_creator_rig(e, true, c.word(1));
        let has_code = c.word(0) != 0;
        e.register_double(OBJ_SLOT_BASE + 0x64, move |_, _| {
            (if has_code { 0x4000u32 } else { 0 }).into_ret()
        });
        let sh = e.mem.alloc(0x30);
        e.mem.set_u32(sh, OBJ_VT);
        vec![creator, sh]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_7980,
        d3d_program_creators::asm_create_vertex_shader_from_file(
            Ptr, u32, u32, u32, u32, u32, u32, u32, u32
        ) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00aa_13e0, 0x00aa_0020])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        let mode = c.word(0);
        let hr = if mode == 2 { 0x8000_4005 } else { 0 };
        let (creator, _) = setup_creator_rig(e, mode != 1, hr);
        if mode == 0 {
            e.register(0x00aa_13e0, |_, _| 0u32.into_ret());
        }
        let slots: Vec<u32> = (0..0x28).map(|i| OBJ_SLOT_BASE + 4 * i).collect();
        e.put_vtable(0x010e_f87c, &slots);
        vec![creator, 0x7000, 0x7100, 0, 0, 0x6000, 5, 1, 9]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_7af0,
        d3d_program_creators::asm_create_vertex_shader_from_buffer(
            Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32
        ) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00aa_13e0, 0x00aa_0020])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        let mode = c.word(0);
        let hr = if mode == 2 { 0x8000_4005 } else { 0 };
        let (creator, _) = setup_creator_rig(e, mode != 1, hr);
        if mode == 0 {
            e.register(0x00aa_13e0, |_, _| 0u32.into_ret());
        }
        let slots: Vec<u32> = (0..0x28).map(|i| OBJ_SLOT_BASE + 4 * i).collect();
        e.put_vtable(0x010e_f87c, &slots);
        vec![creator, 0x7200, 0x400, 0x7100, 0, 0, 0x6000, 5, 1, 9]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_7c60,
        d3d_program_creators::asm_create_pixel_shader_from_file(
            Ptr, u32, u32, u32, u32, u32
        ) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00aa_13e0, 0x00aa_0020])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        let mode = c.word(0);
        let hr = if mode == 2 { 0x8000_4005 } else { 0 };
        let (creator, _) = setup_creator_rig(e, mode != 1, hr);
        if mode == 0 {
            e.register(0x00aa_13e0, |_, _| 0u32.into_ret());
        }
        let slots: Vec<u32> = (0..0x28).map(|i| OBJ_SLOT_BASE + 4 * i).collect();
        e.put_vtable(0x010e_f7d4, &slots);
        vec![creator, 0x7000, 0x7100, 0, 0, 9]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_7d80,
        d3d_program_creators::asm_create_pixel_shader_from_buffer(
            Ptr, u32, u32, u32, u32, u32, u32
        ) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00aa_13e0, 0x00aa_0020])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        let mode = c.word(0);
        let hr = if mode == 2 { 0x8000_4005 } else { 0 };
        let (creator, _) = setup_creator_rig(e, mode != 1, hr);
        if mode == 0 {
            e.register(0x00aa_13e0, |_, _| 0u32.into_ret());
        }
        let slots: Vec<u32> = (0..0x28).map(|i| OBJ_SLOT_BASE + 4 * i).collect();
        e.put_vtable(0x010e_f7d4, &slots);
        vec![creator, 0x7200, 0x400, 0x7100, 0, 0, 9]
    })
    .run()
    .assert_same();
}

#[test]
fn program_creators_asm_xenon_and_obj_loaders() {
    Diff::new(entry!(
        0x00e9_7ea0,
        d3d_program_creators::asm_load_shader_code_from_file(
            Ptr, u32, u32, u32, u32, u32, u32
        ) -> bool
    ))
    .family(&SHADER)
    .family(&CRT)
    .goes_by_address(&[
        0x00aa_0020,
        0x00aa_1070,
        0x00aa_10f0,
        0x0040_4d80,
        0x00ee_6e4c,
    ])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let (creator, _) = setup_creator_rig(e, true, 0);
        let data = e.mem.alloc(0x20);
        e.mem.write(data, b"ASM_CODE_BYTES!!");
        e.register_double(OBJ_SLOT_BASE + 0xc, move |_, _| data.into_ret());
        e.register(OBJ_SLOT_BASE + 0x10, |_, _| 16u32.into_ret());
        e.register(0x00aa_1070, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
        e.register(0x00aa_10f0, |_, _| Ret::default());
        e.register(0x0040_4d80, |_, a| a[0].into_ret());
        let mode = c.word(0);
        e.mem.set_u32(0x011a_c228, FILE_ACCESS);
        e.register_double(FILE_ACCESS, move |_, _| u32::from(mode != 1).into_ret());
        let code_buf = e.mem.alloc(8);
        e.mem.set_u32(code_buf, OBJ_VT);
        let err_buf = e.mem.alloc(8);
        e.mem.set_u32(err_buf, OBJ_VT);
        e.register_double(0x00ee_6e4c, move |e, a| {
            let (cb, eb, hr) = match mode {
                2 => (code_buf, err_buf, 0x8000_0000u32),
                3 => (0, 0, 0x8000_0000),
                _ => (code_buf, err_buf, 0),
            };
            e.mem.set_u32(a[4], cb);
            e.mem.set_u32(a[5], eb);
            hr.into_ret()
        });
        let file = if mode == 0 {
            0
        } else {
            let f = e.mem.alloc(0x10);
            e.mem.set_cstr(f, b"shader.vsh");
            f
        };
        let outs = e.mem.alloc(0x10);
        vec![creator, file, outs, outs + 4, outs + 8, outs + 12, 7]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_8080,
        d3d_program_creators::asm_load_shader_code_from_buffer(
            Ptr, u32, u32, u32, u32, u32, u32, u32
        ) -> bool
    ))
    .family(&SHADER)
    .family(&CRT)
    .goes_by_address(&[
        0x00aa_0020,
        0x00aa_1070,
        0x00aa_10f0,
        0x0040_4d80,
        0x00ee_6e52,
    ])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        let (creator, _) = setup_creator_rig(e, true, 0);
        let data = e.mem.alloc(0x20);
        e.mem.write(data, b"ASM_BUF_BYTES!!!");
        e.register_double(OBJ_SLOT_BASE + 0xc, move |_, _| data.into_ret());
        e.register(OBJ_SLOT_BASE + 0x10, |_, _| 16u32.into_ret());
        e.register(0x00aa_1070, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
        e.register(0x00aa_10f0, |_, _| Ret::default());
        e.register(0x0040_4d80, |_, a| a[0].into_ret());
        let mode = c.word(0);
        let code_buf = e.mem.alloc(8);
        e.mem.set_u32(code_buf, OBJ_VT);
        let err_buf = e.mem.alloc(8);
        e.mem.set_u32(err_buf, OBJ_VT);
        e.register_double(0x00ee_6e52, move |e, a| {
            let (cb, eb, hr) = match mode {
                1 => (code_buf, err_buf, 0x8000_0000u32),
                2 => (0, 0, 0x8000_0000),
                _ => (code_buf, 0, 0),
            };
            e.mem.set_u32(a[5], cb);
            e.mem.set_u32(a[6], eb);
            hr.into_ret()
        });
        let outs = e.mem.alloc(0x10);
        let len = if mode == 0 { 0 } else { 0x40 };
        vec![creator, 0x5000, len, outs, outs + 4, outs + 8, outs + 12, 7]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_81f0,
        d3d_program_creators::obj_load_shader_code_from_file(
            Ptr, u32, u32, u32, u32, u32, u32
        ) -> bool
    ))
    .family(&SHADER)
    .family(&CRT)
    .goes_by_address(&[0x00aa_0020, 0x00aa_1070, 0x00aa_10f0])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, c| {
        let (creator, _) = setup_creator_rig(e, true, 0);
        let mode = c.word(0);
        e.mem.set_u32(0x011a_c228, FILE_ACCESS);
        e.register_double(FILE_ACCESS, move |_, _| u32::from(mode != 1).into_ret());
        e.register_double(0x00fd_f088, move |_, _| {
            (if mode == 2 { u32::MAX } else { 0x444 }).into_ret()
        });
        e.register(0x00fd_f084, |_, _| 6u32.into_ret());
        e.register_double(0x00aa_1070, move |e, a| {
            (if mode == 3 {
                0
            } else {
                e.mem.alloc(a[0].max(1))
            })
            .into_ret()
        });
        e.register(0x00aa_10f0, |_, _| Ret::default());
        e.register_double(0x00fd_f080, move |e, a| {
            e.mem.write(a[1], b"OBJECT");
            e.mem.set_u32(a[3], if mode == 4 { 5 } else { 6 });
            1u32.into_ret()
        });
        e.register(0x00fd_f07c, |_, _| 1u32.into_ret());
        let file = if mode == 0 {
            0
        } else {
            let f = e.mem.alloc(0x10);
            e.mem.set_cstr(f, b"a.obj");
            f
        };
        let outs = e.mem.alloc(0x10);
        vec![creator, file, outs, outs + 4, outs + 8, outs + 12, 1]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_8370,
        d3d_program_creators::obj_load_shader_code_from_buffer(
            Ptr, u32, u32, u32, u32, u32, u32, u32
        ) -> bool
    ))
    .family(&SHADER)
    .family(&CRT)
    .goes_by_address(&[0x00aa_0020, 0x00aa_1070])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        let (creator, _) = setup_creator_rig(e, true, 0);
        e.register(0x00aa_1070, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
        let src = e.mem.alloc(8);
        e.mem.write(src, b"BYTES");
        let outs = e.mem.alloc(0x10);
        vec![
            creator,
            src,
            if c.word(0) != 0 { 5 } else { 0 },
            outs,
            outs + 4,
            outs + 8,
            outs + 12,
            1,
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn geometry_buffer_data_and_group_methods() {
    Diff::new(entry!(
        0x00e8_ee80,
        d3d_geometry_buffers::renderer_data_delete(Ptr, u32) -> Ptr
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        setup_base(e);
        e.register(0x00aa_4060, |_, _| Ret::default());
        vec![e.mem.alloc(0x10), c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_eee0,
        d3d_geometry_buffers::buffer_data_remove_ib(Ptr)
    ))
    .family(&SHADER)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_base(e);
        let data = e.mem.alloc(0x54);
        if c.word(0) != 0 {
            let ib = e.mem.alloc(8);
            e.mem.set_u32(ib, OBJ_VT);
            e.mem.set_u32(data + 0x34, ib);
        }
        e.mem.set_u32(data + 0x30, 99);
        vec![data]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_ef10,
        d3d_geometry_buffers::buffer_data_set_stream_count(Ptr, u32)
    ))
    .family(&SHADER)
    .family(&CRT)
    .goes_by_address(&[0x00aa_1070, 0x00aa_10f0])
    .inputs(&[Input::Of(&[1, 2, 4]), Input::Flag])
    .setup(|e, c| {
        setup_base(e);
        e.register(0x00aa_1070, |e, a| e.mem.alloc(a[0].max(4)).into_ret());
        e.register(0x00aa_10f0, |_, _| Ret::default());
        e.register(0x00aa_4060, |_, _| Ret::default());
        let data = setup_buffer_data(e, 2, c.word(1) != 0);
        vec![data, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_f010,
        d3d_geometry_buffers::buffer_data_set_fvf(Ptr, u32)
    ))
    .family(&SHADER)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_base(e);
        let data = e.mem.alloc(0x54);
        if c.word(0) != 0 {
            let decl = e.mem.alloc(8);
            e.mem.set_u32(decl, OBJ_VT);
            e.mem.set_u32(data + 0x10, decl);
        }
        vec![data, 0x142]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_f040,
        d3d_geometry_buffers::buffer_data_set_declaration(Ptr, u32)
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        setup_base(e);
        let data = e.mem.alloc(0x54);
        e.mem.set_u32(data + 0xc, 0x42);
        let first = e.mem.alloc(8);
        e.mem.set_u32(first, OBJ_VT);
        let second = e.mem.alloc(8);
        e.mem.set_u32(second, OBJ_VT);
        let (old, new) = match c.word(0) {
            0 => (0, first),
            1 => (first, first),
            2 => (first, second),
            _ => (first, 0),
        };
        e.mem.set_u32(data + 0x10, old);
        vec![data, new]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_f080,
        d3d_geometry_buffers::buffer_data_contains_vertex_data(Ptr, u32) -> bool
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[0, 3, 4, 5, 7, 8, 13, 14, 15]), Input::Flag])
    .setup(|e, c| {
        let data = e.mem.alloc(0x54);
        e.mem.set_u32(
            data + 4,
            if c.word(1) != 0 {
                0x0380_0000
            } else {
                0x0060_0000
            },
        );
        vec![data, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_f0f0,
        d3d_geometry_buffers::buffer_data_destruct(Ptr)
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00aa_10f0])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_base(e);
        e.register(0x00aa_10f0, |_, _| Ret::default());
        let data = setup_buffer_data(e, 2, c.word(0) != 0);
        if c.word(0) != 0 {
            let ib = e.mem.alloc(8);
            e.mem.set_u32(ib, OBJ_VT);
            let decl = e.mem.alloc(8);
            e.mem.set_u32(decl, OBJ_VT);
            e.mem.set_u32(data + 0x34, ib);
            e.mem.set_u32(data + 0x10, decl);
        }
        vec![data]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_f170,
        d3d_geometry_buffers::buffer_data_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00aa_10f0])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        setup_base(e);
        e.register(0x00aa_10f0, |_, _| Ret::default());
        e.register(0x00aa_4060, |_, _| Ret::default());
        vec![setup_buffer_data(e, 1, false), c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_47c0,
        d3d_geometry_buffers::buffer_data_construct(Ptr) -> Ptr
    ))
    .family(&SHADER)
    .setup(|e, _| {
        let this = e.mem.alloc(0x54);
        e.mem.write(this, &[0xcc; 0x54]);
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_8730,
        d3d_geometry_buffers::group_add_object(Ptr, Ptr)
    ))
    .family(&SHADER)
    .setup(|e, _| {
        setup_base(e);
        vec![e.mem.alloc(0x10), e.mem.alloc(0x24)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_8750,
        d3d_geometry_buffers::group_remove_object(Ptr, Ptr)
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[0, 2])])
    .setup(|e, c| {
        setup_base(e);
        let group = e.mem.alloc(0x10);
        e.mem.set_u32(group, OBJ_VT);
        e.mem.set_u32(group + 4, 2);
        let data = e.mem.alloc(0x54);
        e.mem.set_u32(data + 8, group);
        e.mem.set_u32(data + 0x20, c.word(0));
        vec![group, data]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_8790,
        d3d_geometry_buffers::group_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00aa_1460])
    .inputs(&[Input::Of(&[0, 1]), Input::Flag])
    .setup(|e, c| {
        setup_base(e);
        e.register(0x00aa_1460, |_, _| Ret::default());
        let group = e.mem.alloc(0x10);
        if c.word(1) != 0 {
            let held = e.mem.alloc(8);
            e.mem.set_u32(held, OBJ_VT);
            e.mem.set_u32(group + 8, held);
        }
        vec![group, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn dynamic_geometry_group_methods() {
    Diff::new(entry!(
        0x00a9_3c50,
        d3d_geometry_buffers::vb_dynamic_set_array_remove_at(Ptr, u32) -> u32
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        let arr = e.mem.alloc(0x10);
        let data = e.mem.alloc(12);
        e.mem.set_u32(arr + 4, data);
        e.mem.set_u32(data, 0x111);
        e.mem.set_u32(data + 8, 0x333);
        e.mem.set_u16(arr + 0xa, 3);
        e.mem.set_u16(arr + 0xc, 2);
        vec![arr, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_5230,
        d3d_geometry_buffers::create_buffer_record(u32, u32, u32, u32) -> u32
    ))
    .family(&SHADER)
    .family(&CRT)
    .inputs(&[Input::Of(&[0x800, 0x801]), Input::Flag, Input::Flag])
    .setup(|e, c| {
        setup_base(e);
        let ok = c.word(2) != 0;
        let alloc_vt = e.mem.alloc(0xc);
        e.mem.set_u32(alloc_vt + 4, 0x0e42_0004);
        e.register_double(0x0e42_0004, move |e, a| {
            (if ok { e.mem.alloc(e.mem.u32(a[1])) } else { 0 }).into_ret()
        });
        let alloc = e.mem.alloc(4);
        e.mem.set_u32(alloc, alloc_vt);
        let holder = e.mem.alloc(4);
        e.mem.set_u32(holder, alloc);
        e.mem.set_u32(0x011f_6080, holder);
        let dev = if c.word(1) != 0 {
            let d = e.mem.alloc(8);
            e.mem.set_u32(d, OBJ_VT);
            d
        } else {
            0
        };
        vec![c.word(0), dev, 3, 4]
    })
    .run()
    .assert_same();

    let configure = |diff: Diff, slot: u32| {
        diff.family(&SHADER)
            .family(&CRT)
            .inputs(&[Input::Of(&[0, 1, 2])])
            .setup(move |e, c| {
                setup_base(e);
                let group = e.mem.alloc(0x10);
                e.mem.set_u32(group, OBJ_VT);
                let obj = e.mem.alloc(0x40);
                let mode = c.word(0);
                if mode != 0 {
                    let bd = setup_buffer_data(e, if mode == 2 { 2 } else { 0 }, false);
                    if mode == 1 {
                        e.mem.set_u32(bd + 0x28, 0);
                    }
                    e.mem.set_u32(obj + slot, bd);
                }
                vec![group, obj]
            })
    };
    Diff::new(entry!(
        0x00e9_50f0,
        d3d_geometry_buffers::dynamic_group_remove_object(Ptr, u32)
    ))
    .with(|d| configure(d, 0x34u32))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e9_5140,
        d3d_geometry_buffers::dynamic_group_remove_object_ov2(Ptr, u32)
    ))
    .with(|d| configure(d, 0x28u32))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e9_5190,
        d3d_geometry_buffers::dynamic_group_remove_object_ov3(Ptr, u32)
    ))
    .with(|d| configure(d, 0x1cu32))
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_51e0,
        d3d_geometry_buffers::dynamic_group_release_chip(Ptr, u32, u32)
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00a8_9af0])
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag])
    .setup(|e, c| {
        setup_base(e);
        e.register(0x00a8_9af0, |_, _| Ret::default());
        let bd = e.mem.alloc(0x54);
        let chips = e.mem.alloc(8);
        let chip = e.mem.alloc(0x10);
        e.mem.set_u32(chip + 4, 0x4444);
        if c.word(1) != 0 {
            e.mem.set_u32(chip + 8, 0x8888);
        }
        e.mem.set_u32(chips + 4, chip);
        e.mem.set_u32(bd + 0x20, 2);
        e.mem.set_u32(bd + 0x28, chips);
        vec![0, bd, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_53c0,
        d3d_geometry_buffers::dynamic_group_add_object(Ptr, u32, u32, u32)
    ))
    .family(&SHADER)
    .goes_by_address(&[0x0043_b300, 0x00a6_7090])
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(|e, c| {
        setup_base(e);
        e.register(0x00aa_3e40, |e, a| e.mem.alloc(a[1]).into_ret());
        e.register(0x0043_b300, |_, _| 1u32.into_ret());
        e.register(0x00a6_7090, |_, _| Ret::default());
        e.mem
            .set_u32(0x011b_f558, if c.word(1) != 0 { 4 } else { 0 });
        let rtti = e.mem.alloc(8);
        let mode = c.word(0);
        if mode == 1 {
            e.mem.set_u32(rtti + 4, 0x011f_4a88);
        }
        e.register_double(OBJ_SLOT_BASE + 8, move |_, _| rtti.into_ret());
        let data = e.mem.alloc(0x38);
        e.mem.set_u32(data, OBJ_VT);
        e.mem.set_u16(data + 0xc, 0x1001);
        e.mem.set_u32(data + 0x24, 1);
        if c.word(1) != 0 {
            e.mem.set_u32(data + 0x28, 1);
        }
        let part = if mode >= 2 {
            let p = e.mem.alloc(0x2c);
            e.mem.set_u16(p + 0x22, if mode == 3 { 1 } else { 0 });
            p
        } else {
            0
        };
        if mode == 2 && c.word(1) == 0 {
            e.mem.set_u32(part + 0x28, 0x5555);
        }
        let group = e.mem.alloc(0x10);
        vec![group, data, 0, part]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_5500,
        d3d_geometry_buffers::dynamic_group_add_object_ov2(Ptr, u32)
    ))
    .family(&SHADER)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_base(e);
        e.register(0x00aa_3e40, |e, a| e.mem.alloc(a[1]).into_ret());
        let obj = e.mem.alloc(0x20);
        if c.word(0) != 0 {
            e.mem.set_u32(obj + 0x1c, 0x5555);
        }
        vec![e.mem.alloc(0x10), obj]
    })
    .run()
    .assert_same();

    let configure = |diff: Diff| {
        diff.family(&SHADER)
            .goes_by_address(&[0x00b6_01a0, 0x00aa_10f0])
            .inputs(&[Input::Of(&[0, 1])])
            .setup(|e, c| {
                setup_base(e);
                for addr in [0x00b6_01a0, 0x00aa_10f0, 0x00aa_4060] {
                    e.register(addr, |_, _| Ret::default());
                }
                let obj = e.mem.alloc(0x10);
                e.mem.set_u32(obj + 4, 0x6600);
                e.mem.set_u32(obj + 8, 0x7700);
                vec![obj, c.word(0)]
            })
    };
    Diff::new(entry!(
        0x00e9_52c0,
        d3d_geometry_buffers::buffer_map_base_delete(Ptr, u32) -> Ptr
    ))
    .with(configure)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e9_5300,
        d3d_geometry_buffers::buffer_map_delete(Ptr, u32) -> Ptr
    ))
    .with(configure)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e9_5340,
        d3d_geometry_buffers::chip_map_base_delete(Ptr, u32) -> Ptr
    ))
    .with(configure)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e9_5380,
        d3d_geometry_buffers::chip_map_delete(Ptr, u32) -> Ptr
    ))
    .with(configure)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e9_5780,
        d3d_geometry_buffers::record_array_delete(Ptr, u32) -> Ptr
    ))
    .with(configure)
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_57b0,
        d3d_geometry_buffers::dynamic_group_construct(Ptr) -> Ptr
    ))
    .family(&SHADER)
    .family(&CRT)
    .goes_by_address(&[0x00aa_1070])
    .setup(|e, _| {
        setup_base(e);
        e.register(0x00aa_1070, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
        vec![e.mem.alloc(0x50)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_5b10,
        d3d_geometry_buffers::dynamic_group_create() -> u32
    ))
    .family(&SHADER)
    .family(&CRT)
    .goes_by_address(&[0x00aa_1070])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_base(e);
        e.register(0x00aa_1070, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
        let mode = c.word(0);
        let alloc_vt = e.mem.alloc(0xc);
        e.mem.set_u32(alloc_vt + 4, 0x0e42_0004);
        e.register_double(0x0e42_0004, move |e, a| {
            (if mode == 0 {
                0
            } else {
                e.mem.alloc(e.mem.u32(a[1]))
            })
            .into_ret()
        });
        let alloc = e.mem.alloc(4);
        e.mem.set_u32(alloc, alloc_vt);
        let holder = e.mem.alloc(4);
        e.mem.set_u32(holder, alloc);
        e.mem.set_u32(0x011f_6080, holder);
        if mode == 2 {
            e.mem.set_u32(0x0126_fa38, 0x9999);
        }
        vec![]
    })
    .run()
    .assert_same();

    let setup_populated_group = |e: &mut Engine| -> u32 {
        setup_base(e);
        for addr in [0x00e9_1fd0, 0x00aa_1460, 0x00b6_01a0, 0x00aa_10f0] {
            e.register(addr, |_, _| Ret::default());
        }
        e.register(OBJ_SLOT_BASE + 4, |_, a| a[1].into_ret());
        let g = e.mem.alloc(0x50);
        e.mem.set_u32(0x0126_fa38, g);
        let rec = e.mem.alloc(0x18);
        let obj1 = e.mem.alloc(8);
        e.mem.set_u32(obj1, OBJ_VT);
        let obj2 = e.mem.alloc(8);
        e.mem.set_u32(obj2, OBJ_VT);
        e.mem.set_u32(rec + 0xc, obj1);
        e.mem.set_u32(rec + 0x10, obj2);
        let rec_node = e.mem.alloc(0xc);
        e.mem.set_u32(rec_node + 4, 1);
        e.mem.set_u32(rec_node + 8, rec);
        let b_buckets = e.mem.alloc(0x10);
        e.mem.set_u32(b_buckets + 4, rec_node);
        e.mem.set_u32(g + 0xc, OBJ_VT);
        e.mem.set_u32(g + 0x10, 4);
        e.mem.set_u32(g + 0x14, b_buckets);
        let chip = e.mem.alloc(0x20);
        e.mem.set_u32(chip + 8, 9);
        let chip_node = e.mem.alloc(0xc);
        e.mem.set_u32(chip_node + 4, 2);
        e.mem.set_u32(chip_node + 8, chip);
        let c_buckets = e.mem.alloc(0x10);
        e.mem.set_u32(c_buckets + 8, chip_node);
        e.mem.set_u32(g + 0x1c, OBJ_VT);
        e.mem.set_u32(g + 0x20, 4);
        e.mem.set_u32(g + 0x24, c_buckets);
        let records = e.mem.alloc(8);
        let arr_rec = e.mem.alloc(0x18);
        e.mem.set_u32(records + 4, arr_rec);
        let chips = e.mem.alloc(8);
        let chip_a = e.mem.alloc(0x20);
        let chip_b = e.mem.alloc(0x20);
        e.mem.set_u32(chip_a + 8, 5);
        e.mem.set_u32(chip_b + 8, 6);
        e.mem.set_u32(chips, chip_a);
        e.mem.set_u32(chips + 4, chip_b);
        e.mem.set_u32(g + 0x30, records);
        e.mem.set_u32(g + 0x40, chips);
        for off in [0x34u32, 0x36, 0x44, 0x46] {
            e.mem.set_u16(g + off, 2);
        }
        e.mem.set_u16(g + 0x38, 1);
        e.mem.set_u16(g + 0x48, 2);
        g
    };

    Diff::new(entry!(
        0x00e9_4f30,
        d3d_geometry_buffers::dynamic_group_purge(Ptr)
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00e9_1fd0, 0x00aa_1460])
    .setup(move |e, _| vec![setup_populated_group(e)])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_5880,
        d3d_geometry_buffers::dynamic_group_destruct(Ptr)
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00e9_1fd0, 0x00aa_1460, 0x00b6_01a0, 0x00aa_10f0])
    .setup(move |e, _| vec![setup_populated_group(e)])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_5b40,
        d3d_geometry_buffers::dynamic_group_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00e9_1fd0, 0x00aa_1460, 0x00b6_01a0, 0x00aa_10f0])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(move |e, c| vec![setup_populated_group(e), c.word(0)])
    .run()
    .assert_same();
}
