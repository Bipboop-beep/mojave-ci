//! Differential tests for `d3d_dx9_render_state` (`gamebryo-063`, 21 functions).

use super::d3d_shaders_core::{setup_base, OBJ_SLOT_BASE, OBJ_VT};
use super::ROUNDING_BY_THREAD;
use engine_core::entry;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::shader::{d3d_dx9_render_state, SHADER};

const BY_ADDR: &[u32] = &[
    0x0043_a010,
    0x00a5_c200,
    0x00aa_13e0,
    0x00aa_1460,
    0x00aa_2080,
    0x00ba_3aa0,
    0x00e6_8810,
    0x00e8_0630,
    0x00ec_44d0,
    0x00ec_61c0,
    0x00ec_7f1e,
];

const NI_NEW: u32 = 0x00aa_13e0;
const NI_DELETE: u32 = 0x00aa_1460;
const OBJECT_NET_CONSTRUCT: u32 = 0x00a5_c200;
const MEMBER_SET_UP: u32 = 0x00e6_8810;
const MEMCPY: u32 = 0x00ec_44d0;
const MEMSET: u32 = 0x00ec_61c0;

fn setup_dx9_rs(e: &mut Engine) -> (u32, u32, u32) {
    setup_base(e);
    e.map(0x0101_e000, 0x1000);
    e.map(0x0107_1000, 0x1000);
    e.map(0x010f_0000, 0x1000);
    e.map(0x011b_f000, 0x2000);
    e.map(0x011f_4000, 0x1000);
    e.map(0x0126_f000, 0x1000);
    e.set_global(0x0101_e568, 255.0f64);
    e.set_global(0x0107_18c0, 1e-5f32);
    e.mem.set_u32(0x010f_088c + 0x104, OBJ_SLOT_BASE);
    let mat_rec = e.mem.alloc(0x80);
    e.mem.set_u32(0x011f_4a64, mat_rec);
    for addr in [NI_DELETE, OBJECT_NET_CONSTRUCT, MEMBER_SET_UP] {
        e.register(addr, |_, _| Ret::default());
    }
    e.register(NI_NEW, |e, a| e.mem.alloc(a[0].max(4)).into_ret());
    e.register(MEMSET, |e, a| {
        for i in 0..a[2] {
            e.mem.set_u8(a[0] + i, a[1].to_le_bytes()[0]);
        }
        a[0].into_ret()
    });
    e.register(MEMCPY, |e, a| {
        for i in 0..a[2] {
            let b = e.mem.u8(a[1] + i);
            e.mem.set_u8(a[0] + i, b);
        }
        a[0].into_ret()
    });
    let dev = e.mem.alloc(8);
    e.mem.set_u32(dev, OBJ_VT);
    let rend = e.mem.alloc(0x600);
    e.mem.set_u32(rend + 0x288, dev);
    let rs = e.mem.alloc(0x1248);
    e.mem.set_u32(rs, OBJ_VT);
    e.mem.set_u32(rs + 0x10f8, dev);
    e.mem.set_u32(rs + 0x10fc, rend);
    (rs, dev, rend)
}

#[test]
fn dx9_render_state_shader_and_fvf_accessors() {
    Diff::new(entry!(
        0x00e9_0d80,
        d3d_dx9_render_state::init_shader_state(Ptr)
    ))
    .family(&SHADER)
    .goes_by_address(BY_ADDR)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        let (rs, _, _) = setup_dx9_rs(e);
        e.mem.set_u8(rs + 0x1100, 1);
        e.mem.set_u32(rs + 0x1104, 0xaa);
        e.mem.set_u32(rs + 0x110c, 0xbb);
        vec![rs]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_0db0,
        d3d_dx9_render_state::save_vertex_format_and_decl(Ptr)
    ))
    .family(&SHADER)
    .goes_by_address(BY_ADDR)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        let (rs, _, _) = setup_dx9_rs(e);
        e.mem.set_u32(rs + 0x1104, 0x1122);
        e.mem.set_u32(rs + 0x110c, 0x3344);
        vec![rs]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_0dd0,
        d3d_dx9_render_state::restore_vertex_format_and_decl(Ptr)
    ))
    .family(&SHADER)
    .goes_by_address(BY_ADDR)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        let (rs, _, _) = setup_dx9_rs(e);
        vec![rs]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_0df0,
        d3d_dx9_render_state::get_software_vertex_processing(Ptr) -> u8
    ))
    .family(&SHADER)
    .goes_by_address(BY_ADDR)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        let (rs, _, _) = setup_dx9_rs(e);
        e.mem.set_u8(rs + 0x1114, c.word(0) as u8);
        vec![rs]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_0e40,
        d3d_dx9_render_state::get_vertex_shader(Ptr) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(BY_ADDR)
    .inputs(&[Input::Of(&[0, 0x5555])])
    .setup(|e, c| {
        let (rs, _, _) = setup_dx9_rs(e);
        e.mem.set_u32(rs + 0x10e0, c.word(0));
        vec![rs]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_0e50,
        d3d_dx9_render_state::restore_vertex_shader(Ptr)
    ))
    .family(&SHADER)
    .goes_by_address(BY_ADDR)
    .inputs(&[Input::Of(&[0x6666])])
    .setup(|e, c| {
        let (rs, _, _) = setup_dx9_rs(e);
        e.mem.set_u32(rs + 0x10e4, c.word(0));
        vec![rs]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_0e70,
        d3d_dx9_render_state::clear_vertex_shader(Ptr, u32)
    ))
    .family(&SHADER)
    .goes_by_address(BY_ADDR)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        let (rs, _, _) = setup_dx9_rs(e);
        let s = 0x7777u32;
        if c.word(0) & 1 != 0 {
            e.mem.set_u32(rs + 0x10e0, s);
        }
        if c.word(0) & 2 != 0 {
            e.mem.set_u32(rs + 0x10e4, s);
        }
        vec![rs, s]
    })
    .run()
    .assert_same();
}

#[test]
fn dx9_render_state_fvf_decl_and_sampler_ops() {
    Diff::new(entry!(
        0x00e9_0ec0,
        d3d_dx9_render_state::set_fvf(Ptr, u32, u8)
    ))
    .family(&SHADER)
    .goes_by_address(BY_ADDR)
    .inputs(&[
        Input::Of(&[0, 0x10, 0x20]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, c| {
        let (rs, _, _) = setup_dx9_rs(e);
        e.mem.set_u8(rs + 0x1100, c.word(2) as u8);
        e.mem.set_u32(rs + 0x1104, 0x10);
        vec![rs, c.word(0), c.word(1)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00e9_0f20, d3d_dx9_render_state::get_fvf(Ptr) -> u32))
        .family(&SHADER)
        .goes_by_address(BY_ADDR)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            let (rs, _, _) = setup_dx9_rs(e);
            e.mem.set_u8(rs + 0x1100, c.word(0) as u8);
            e.mem.set_u32(rs + 0x1104, 0x142);
            vec![rs]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00e9_0f40, d3d_dx9_render_state::restore_fvf(Ptr)))
        .family(&SHADER)
        .goes_by_address(BY_ADDR)
        .inputs(&[Input::Of(&[0x152])])
        .setup(|e, c| {
            let (rs, _, _) = setup_dx9_rs(e);
            e.mem.set_u32(rs + 0x1108, c.word(0));
            vec![rs]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00e9_0f60,
        d3d_dx9_render_state::clear_fvf(Ptr, u32)
    ))
    .family(&SHADER)
    .goes_by_address(BY_ADDR)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let (rs, _, _) = setup_dx9_rs(e);
        let m = c.word(0);
        if m == 1 {
            e.mem.set_u8(rs + 0x1100, 1);
        }
        e.mem
            .set_u32(rs + 0x1104, if m == 2 || m == 4 { 0x10 } else { 0x99 });
        e.mem
            .set_u32(rs + 0x1108, if m == 3 || m == 4 { 0x10 } else { 0x99 });
        vec![rs, if m == 0 { 0 } else { 0x10 }]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_1020,
        d3d_dx9_render_state::get_vertex_declaration(Ptr) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(BY_ADDR)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        let (rs, _, _) = setup_dx9_rs(e);
        e.mem.set_u8(rs + 0x1100, c.word(0) as u8);
        e.mem.set_u32(rs + 0x110c, 0x2000);
        vec![rs]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_1040,
        d3d_dx9_render_state::restore_vertex_declaration(Ptr)
    ))
    .family(&SHADER)
    .goes_by_address(BY_ADDR)
    .inputs(&[Input::Of(&[0x2100])])
    .setup(|e, c| {
        let (rs, _, _) = setup_dx9_rs(e);
        e.mem.set_u32(rs + 0x1110, c.word(0));
        vec![rs]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_1060,
        d3d_dx9_render_state::clear_vertex_declaration(Ptr, u32)
    ))
    .family(&SHADER)
    .goes_by_address(BY_ADDR)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let (rs, _, _) = setup_dx9_rs(e);
        let m = c.word(0);
        e.mem.set_u8(rs + 0x1100, u8::from(m != 1));
        e.mem
            .set_u32(rs + 0x110c, if m == 2 || m == 4 { 0x2200 } else { 0x99 });
        e.mem
            .set_u32(rs + 0x1110, if m == 3 || m == 4 { 0x2200 } else { 0x99 });
        vec![rs, if m == 0 { 0 } else { 0x2200 }]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_10f0,
        d3d_dx9_render_state::get_sampler_state(Ptr, u32, u32) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(BY_ADDR)
    .inputs(&[Input::Of(&[1, 3]), Input::Of(&[1, 6])])
    .setup(|e, c| {
        let (rs, _, _) = setup_dx9_rs(e);
        e.mem.set_u16(0x0126_f92c + 2, 2);
        e.mem.set_u16(0x0126_f92c + 12, 5);
        let idx = c.word(0) * 5 + 2;
        e.mem.set_u32(rs + 0xe20 + idx * 8, 0xabcd_0001 + c.word(0));
        vec![rs, c.word(0), c.word(1)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_1120,
        d3d_dx9_render_state::restore_sampler_state(Ptr, u32, u32)
    ))
    .family(&SHADER)
    .goes_by_address(BY_ADDR)
    .inputs(&[Input::Of(&[1, 6])])
    .setup(|e, c| {
        let (rs, _, _) = setup_dx9_rs(e);
        e.mem.set_u16(0x0126_f92c + 2, 3);
        e.mem.set_u16(0x0126_f92c + 12, 5);
        let idx = 2 * 5 + 3;
        e.mem.set_u32(rs + 0xe24 + idx * 8, 0xfeed_face);
        vec![rs, 2, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn dx9_render_state_lifecycle_caps_and_init() {
    Diff::new(entry!(
        0x00e9_1160,
        d3d_dx9_render_state::deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&SHADER)
    .goes_by_address(BY_ADDR)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        let (rs, _, _) = setup_dx9_rs(e);
        vec![rs, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_1190,
        d3d_dx9_render_state::set_software_vertex_processing(Ptr, u8)
    ))
    .family(&SHADER)
    .goes_by_address(BY_ADDR)
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1]), Input::Of(&[0, 1])])
    .setup(|e, c| {
        let (rs, _, rend) = setup_dx9_rs(e);
        e.mem.set_u8(rs + 0x1114, c.word(0) as u8);
        e.mem.set_u8(rend + 0x5d5, c.word(1) as u8);
        e.mem.set_u32(rs + 0x10e0, 0x3333);
        vec![rs, c.word(2)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_11e0,
        d3d_dx9_render_state::init_render_states(Ptr)
    ))
    .family(&SHADER)
    .goes_by_address(BY_ADDR)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1])])
    .setup(|e, c| {
        let (rs, _, _) = setup_dx9_rs(e);
        if c.word(0) != 0 {
            e.mem.set_u32(rs + 0x1138, 0x4000);
        }
        if c.word(1) != 0 {
            e.mem.set_u32(rs + 8, 1);
        }
        e.mem.set_u32(rs + 0x38, 5);
        e.mem.set_u32(rs + 0x3c, 6);
        let pairs = [
            (7u32, 1u32),
            (0xbe, 2),
            (0xbf, 3),
            (0xc0, 4),
            (0x16, 2),
            (u32::MAX, 0),
        ];
        for (i, &(s, v)) in pairs.iter().enumerate() {
            e.mem.set_u32(0x011b_fce8 + (i as u32) * 8, s);
            e.mem.set_u32(0x011b_fce8 + (i as u32) * 8 + 4, v);
        }
        e.mem.set_u32(0x011f_4998, 0.333_333_34f32.to_bits());
        e.mem.set_u32(0x011f_499c, 0.666_666_7f32.to_bits());
        e.mem.set_u32(0x011f_49a0, 0.996_078_43f32.to_bits());
        vec![rs]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00e9_14e0, d3d_dx9_render_state::read_caps(Ptr)))
        .family(&SHADER)
        .goes_by_address(BY_ADDR)
        .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1]), Input::Of(&[0, 1])])
        .setup(|e, c| {
            let (rs, _, rend) = setup_dx9_rs(e);
            e.mem
                .set_u32(rs + 0x113c, if c.word(0) != 0 { 0x10_0100 } else { 0x100 });
            e.mem.set_u32(rs + 0x1144, 0x05);
            e.mem.set_u32(rs + 0x1148, 0x0a);
            for i in 0..0xbu32 {
                e.mem.set_u32(rs + 0x20 + 4 * i, 1u32 << (i % 4));
            }
            e.mem
                .set_u8(rs + 0x1164, if c.word(1) != 0 { 0x10 } else { 0 });
            e.mem.set_u8(rend + 0x5d4, 1);
            e.mem.set_u8(rend + 0x5d5, c.word(2) as u8);
            vec![rs]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00e9_1590,
        d3d_dx9_render_state::create(u32, u32, u8) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(BY_ADDR)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        let (_, _, rend) = setup_dx9_rs(e);
        let pairs = [(5u32, 0u32), (7, 9), (u32::MAX, 0)];
        for (i, &(s, v)) in pairs.iter().enumerate() {
            e.mem.set_u32(0x011b_fce8 + (i as u32) * 8, s);
            e.mem.set_u32(0x011b_fce8 + (i as u32) * 8 + 4, v);
        }
        let caps = e.mem.alloc(0x130);
        e.mem.set_u32(caps + 4, 0xdead_beef);
        vec![rend, caps, c.word(0)]
    })
    .run()
    .assert_same();
}
