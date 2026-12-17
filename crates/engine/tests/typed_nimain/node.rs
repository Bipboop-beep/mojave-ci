//! Differential tests for `NiNode` (`00a5d940`..`00a5efa0`), including 24-bit vs 53-bit
//! rounding coverage on `ApplyTransform`.

use super::math_world::{sync_doubles, with_cw, ROUNDING_BY_THREAD, WORKER_THREAD};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{node, NIMAIN};

const NI_NODE_RTTI: u32 = 0x011f_4428;
const MATRIX_MULTIPLY: u32 = 0x0043_f8d0;
const MATRIX_TRANSPOSE_TIMES: u32 = 0x00a5_88a0;
const AV_PURGE_RENDERER_DATA: u32 = 0x00a5_9e50;
const AV_PROCESS_CLONE: u32 = 0x00a5_9ec0;
const AV_REGISTER_STREAMABLES: u32 = 0x00a5_9f00;
const AV_IS_EQUAL: u32 = 0x00a5_a260;
const AV_LOAD_BINARY: u32 = 0x00a5_a510;
const AV_LINK_OBJECT: u32 = 0x00a5_a7f0;
const AV_SAVE_BINARY: u32 = 0x00a5_a900;
const AV_CONSTRUCT: u32 = 0x00a5_aa20;
const AV_COPY_MEMBERS: u32 = 0x00a5_ac90;
const AV_GET_VIEWER_STRINGS: u32 = 0x00a5_ad00;
const AV_ATTACH_PARENT: u32 = 0x00a5_9d00;
const CLONE_MAP_LOOKUP: u32 = 0x00a5_3c30;
const STREAM_GET_OBJECT: u32 = 0x00a6_3430;
const STREAM_GET_COUNT: u32 = 0x00a6_3460;
const STREAM_READ_MULTI: u32 = 0x00a6_4670;
const CHILD_ARRAY_SET_SIZE: u32 = 0x0060_bef0;
const CHILD_ARRAY_SET_AT: u32 = 0x004b_0310;
const VIEWER_STRING_NAME: u32 = 0x00a7_d330;
const VIEWER_STRING_BOOL: u32 = 0x00a7_d370;
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
const NI_ALLOCATE: u32 = 0x00aa_13e0;

const FAKE_CHILD_APPLY: u32 = 0x00ff_29a0;
const FAKE_CHILD_PURGE: u32 = 0x00ff_29a4;
const FAKE_CHILD_CLONE: u32 = 0x00ff_29a8;
const FAKE_CHILD_PROC_CLONE: u32 = 0x00ff_29ac;
const FAKE_CHILD_REG: u32 = 0x00ff_29b0;
const FAKE_CHILD_EQ: u32 = 0x00ff_29b4;
const FAKE_NODE_SET_AT: u32 = 0x00ff_29b8;
const FAKE_STREAM_SAVE_LINK: u32 = 0x00ff_29bc;
const FAKE_WRITE: u32 = 0x00ff_29c0;
const FAKE_DELETE_THIS: u32 = 0x00ff_29c4;

fn make_child_vtable(e: &mut Engine) -> u32 {
    let vt = e.mem.alloc(0x100);
    e.mem.set_u32(vt + 0x04, FAKE_DELETE_THIS);
    e.mem.set_u32(vt + 0x48, FAKE_CHILD_CLONE);
    e.mem.set_u32(vt + 0x54, FAKE_CHILD_REG);
    e.mem.set_u32(vt + 0x5c, FAKE_CHILD_EQ);
    e.mem.set_u32(vt + 0x68, FAKE_CHILD_PROC_CLONE);
    e.mem.set_u32(vt + 0x90, FAKE_CHILD_APPLY);
    e.mem.set_u32(vt + 0xd8, FAKE_CHILD_PURGE);
    e.mem.set_u32(vt + 0xf8, FAKE_NODE_SET_AT);
    e.register(FAKE_DELETE_THIS, |_, _| Ret::default());
    e.register(FAKE_CHILD_APPLY, |_, _| Ret::default());
    e.register(FAKE_CHILD_PURGE, |_, _| Ret::default());
    e.register(FAKE_CHILD_CLONE, |_, a| (a[0] + 0x10).into_ret());
    e.register(FAKE_CHILD_PROC_CLONE, |_, _| Ret::default());
    e.register(FAKE_CHILD_REG, |_, _| 1u32.into_ret());
    e.register(FAKE_CHILD_EQ, |_, _| 1u32.into_ret());
    e.register(FAKE_NODE_SET_AT, |_, _| Ret::default());
    vt
}

fn attach_children(e: &mut Engine, node: u32, children: &[u32]) {
    let base = e.mem.alloc((children.len().max(1) * 4) as u32);
    for (i, &ch) in children.iter().enumerate() {
        e.mem.set_u32(base + 4 * i as u32, ch);
    }
    e.mem.set_u32(node + 0xa0, base);
    e.mem.set_u16(node + 0xa4, children.len() as u16);
    e.mem.set_u16(node + 0xa6, children.len() as u16);
    e.mem.set_u16(node + 0xaa, 2);
}

#[test]
fn node_apply_transform() {
    Diff::new(entry!(
        0x00a5_d940,
        node::apply_transform(Ptr, Ptr, Ptr, u32)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[MATRIX_MULTIPLY, 0x0068_15c0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1])])
    .setup(|e, c| {
        let vt = make_child_vtable(e);
        let this = e.mem.alloc(0xac);
        let child1 = e.mem.alloc(0x20);
        let child2 = e.mem.alloc(0x20);
        e.mem.set_u32(child1, vt);
        e.mem.set_u32(child2, vt);
        attach_children(e, this, &[child1, 0, child2]);

        let rot: [f32; 9] = [
            0.8660254,
            -0.3535534,
            0.3535534,
            0.5,
            0.61237246,
            -0.61237246,
            0.0,
            0.70710677,
            0.70710677,
        ];
        for (i, &v) in rot.iter().enumerate() {
            e.mem.set_f32(this + 0x34 + 4 * i as u32, v);
        }
        e.mem.set_f32(this + 0x58, 1.3333334);
        e.mem.set_f32(this + 0x5c, -2.7182817);
        e.mem.set_f32(this + 0x60, 0.6180339);
        e.mem
            .set_f32(this + 0x64, if c.word(1) == 0 { 1.7 } else { 0.33333334 });

        let matrix = e.mem.alloc(0x24);
        let mat: [f32; 9] = [
            0.9123456, 0.2345678, -0.3456789, -0.1234567, 0.9876543, 0.0987654, 0.3654321,
            -0.0456789, 0.9234567,
        ];
        for (i, &v) in mat.iter().enumerate() {
            e.mem.set_f32(matrix + 4 * i as u32, v);
        }
        let trans = e.mem.alloc(0xc);
        e.mem.set_f32(trans, 100.12345);
        e.mem.set_f32(trans + 4, -50.98765);
        e.mem.set_f32(trans + 8, 25.333334);
        vec![this, matrix, trans, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn node_apply_transform_distinguishes_24_bit_and_53_bit_rounding() {
    let run_mode = |cw: u16| -> [u32; 3] {
        let mut e = Engine::new();
        let captured = std::rc::Rc::new(std::cell::Cell::new([0u32; 3]));
        let cap = captured.clone();
        let vt = e.mem.alloc(0x100);
        e.mem.set_u32(vt + 0x90, FAKE_CHILD_APPLY);
        e.register_double(FAKE_CHILD_APPLY, move |e, a| {
            cap.set([e.mem.u32(a[2]), e.mem.u32(a[2] + 4), e.mem.u32(a[2] + 8)]);
            Ret::default()
        });
        e.register(MATRIX_MULTIPLY, |_, a| a[1].into_ret());
        e.register(MATRIX_TRANSPOSE_TIMES, |_, a| a[1].into_ret());
        let this = e.mem.alloc(0xac);
        let child = e.mem.alloc(0x20);
        e.mem.set_u32(child, vt);
        attach_children(&mut e, this, &[child]);
        let two_m24 = f32::from_bits(0x3380_0000);
        let rot: [f32; 9] = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        for (i, &v) in rot.iter().enumerate() {
            e.mem.set_f32(this + 0x34 + 4 * i as u32, v);
        }
        e.mem.set_f32(this + 0x58, 1.0);
        e.mem.set_f32(this + 0x5c, two_m24);
        e.mem.set_f32(this + 0x60, two_m24);
        e.mem.set_f32(this + 0x64, 1.0);
        let matrix = e.mem.alloc(0x24);
        let mat: [f32; 9] = [1.0, 1.0, 1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        for (i, &v) in mat.iter().enumerate() {
            e.mem.set_f32(matrix + 4 * i as u32, v);
        }
        let trans = e.mem.alloc(0xc);
        e.mem.set_f32(trans, 0.0);
        e.mem.set_f32(trans + 4, 0.0);
        e.mem.set_f32(trans + 8, 0.0);
        with_cw(cw, || {
            node::apply_transform(&mut e, Ptr::new(this), Ptr::new(matrix), Ptr::new(trans), 1);
        });
        captured.get()
    };
    assert_ne!(run_mode(MAIN_THREAD), run_mode(WORKER_THREAD));
}

#[test]
fn node_purge_cloning_and_streaming() {
    Diff::new(entry!(0x00a5_dc30, node::purge_renderer_data(Ptr, u32)))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            let vt = make_child_vtable(e);
            e.register(AV_PURGE_RENDERER_DATA, |_, _| Ret::default());
            let this = e.mem.alloc(0xac);
            let ch = e.mem.alloc(8);
            e.mem.set_u32(ch, vt);
            if c.word(0) != 0 {
                attach_children(e, this, &[0, ch]);
            }
            vec![this, 0x5000]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a5_dc80, node::copy_members(Ptr, u32, u32)))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            let vt = make_child_vtable(e);
            e.register(AV_COPY_MEMBERS, |_, _| Ret::default());
            let this = e.mem.alloc(0xac);
            let clone = e.mem.alloc(0xac);
            e.mem.set_u32(clone, vt);
            let ch = e.mem.alloc(8);
            e.mem.set_u32(ch, vt);
            if c.word(0) != 0 {
                attach_children(e, this, &[ch, 0]);
            }
            vec![this, clone, 0x6000]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a5_dce0, node::process_clone(Ptr, u32)))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            let vt = make_child_vtable(e);
            e.register(AV_PROCESS_CLONE, |_, _| Ret::default());
            e.register(CLONE_MAP_LOOKUP, |_, _| 1u32.into_ret());
            let this = e.mem.alloc(0xac);
            let ch = e.mem.alloc(8);
            e.mem.set_u32(ch, vt);
            if c.word(0) != 0 {
                attach_children(e, this, &[0, ch]);
            }
            let cloning = e.mem.alloc(0x10);
            e.mem.set_u32(cloning, 0x7000);
            vec![this, cloning]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a5_dd40, node::load_binary(Ptr, u32)))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0x0020_0005, 0x0000_0005])])
        .setup(|e, c| {
            e.register(AV_LOAD_BINARY, |_, _| Ret::default());
            e.register(STREAM_READ_MULTI, |_, _| Ret::default());
            let this = e.mem.alloc(0xac);
            e.mem.set_u32(this + 0x30, c.word(0));
            vec![this, 0x8000]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a5_e5b0,
        node::register_streamables(Ptr, u32) -> bool
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        let vt = make_child_vtable(e);
        let ok = c.word(0);
        e.register_double(AV_REGISTER_STREAMABLES, move |_, _| ok.into_ret());
        let this = e.mem.alloc(0xac);
        let ch = e.mem.alloc(8);
        e.mem.set_u32(ch, vt);
        attach_children(e, this, &[ch, 0]);
        vec![this, 0x8000]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a5_e600, node::is_equal(Ptr, u32) -> bool))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
        .setup(|e, c| {
            let mode = c.word(0);
            let vt = make_child_vtable(e);
            e.register_double(AV_IS_EQUAL, move |_, _| u32::from(mode != 0).into_ret());
            e.register_double(FAKE_CHILD_EQ, move |_, _| u32::from(mode != 5).into_ret());
            let this = e.mem.alloc(0xac);
            let other = e.mem.alloc(0xac);
            let c1 = e.mem.alloc(8);
            let c2 = e.mem.alloc(8);
            e.mem.set_u32(c1, vt);
            e.mem.set_u32(c2, vt);
            match mode {
                1 => {
                    attach_children(e, this, &[c1]);
                    attach_children(e, other, &[c1, c2]);
                }
                2 => {
                    attach_children(e, this, &[0]);
                    attach_children(e, other, &[c2]);
                }
                3 => {
                    attach_children(e, this, &[c1]);
                    attach_children(e, other, &[0]);
                }
                4 => {
                    attach_children(e, this, &[0, c1]);
                    attach_children(e, other, &[0, c2]);
                }
                5 => {
                    attach_children(e, this, &[c1]);
                    attach_children(e, other, &[c2]);
                }
                _ => {
                    attach_children(e, this, &[0]);
                    attach_children(e, other, &[0]);
                }
            }
            vec![this, other]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a5_e880, node::save_binary(Ptr, u32)))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            e.register(AV_SAVE_BINARY, |_, _| Ret::default());
            e.register(FAKE_WRITE, |_, a| a[2].into_ret());
            e.register(FAKE_STREAM_SAVE_LINK, |_, _| Ret::default());
            let stream_vt = e.mem.alloc(0x40);
            e.mem.set_u32(stream_vt + 0x30, FAKE_STREAM_SAVE_LINK);
            let stream = e.mem.alloc(0x260);
            let out = e.mem.alloc(0x10);
            e.mem.set_u32(out + 4, 4);
            e.mem.set_u32(out + 0xc, FAKE_WRITE);
            e.mem.set_u32(stream, stream_vt);
            e.mem.set_u32(stream + 0x250, out);
            let this = e.mem.alloc(0xac);
            if c.word(0) != 0 {
                attach_children(e, this, &[0x1111, 0, 0x2222]);
            }
            vec![this, stream]
        })
        .run()
        .assert_same();
}

#[test]
fn node_link_viewer_insert_and_create_clone() {
    Diff::new(entry!(0x00a5_e9d0, node::link_object(Ptr, u32)))
        .family(&NIMAIN)
        .goes_by_address(&[CHILD_ARRAY_SET_SIZE])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 2]), Input::Of(&[0x0401_0007, 0x0401_0008])])
        .setup(|e, c| {
            let vt = make_child_vtable(e);
            e.register(AV_LINK_OBJECT, |_, _| Ret::default());
            e.register(CHILD_ARRAY_SET_SIZE, |_, _| Ret::default());
            let counts = std::rc::Rc::new(std::cell::Cell::new(0u32));
            let first = c.word(0);
            let cnt = counts.clone();
            e.register_double(STREAM_GET_COUNT, move |_, _| {
                let n = cnt.get();
                cnt.set(n + 1);
                if n == 0 { first } else { 2 }.into_ret()
            });
            e.register(STREAM_GET_OBJECT, |_, _| 0x3333u32.into_ret());
            let this = e.mem.alloc(0xac);
            e.mem.set_u32(this, vt);
            let stream = e.mem.alloc(0x100);
            e.mem.set_u32(stream + 0xd8, c.word(1));
            vec![this, stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a5_ea70, node::get_viewer_strings(Ptr, u32)))
        .family(&NIMAIN)
        .goes_by_address(&[STRINGS_SET_AT])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            e.map(0x011f_4000, 0x1000);
            e.mem.set_u32(NI_NODE_RTTI, 0x5555_0001);
            e.register(AV_GET_VIEWER_STRINGS, |_, _| Ret::default());
            e.register(VIEWER_STRING_NAME, |_, _| 0x6000_0001u32.into_ret());
            e.register(VIEWER_STRING_BOOL, |_, a| (a[0] + a[1]).into_ret());
            e.register(STRINGS_GROW, |e, a| {
                e.mem.set_u16(a[0] + 8, a[1].to_le_bytes()[0] as u16);
                Ret::default()
            });
            e.register(STRINGS_SET_AT, |e, a| {
                let next = e.mem.u16(a[0] + 0xa) + 1;
                e.mem.set_u16(a[0] + 0xa, next);
                Ret::default()
            });
            let this = e.mem.alloc(0xac);
            if c.word(0) != 0 {
                let bound = e.mem.alloc(0x10);
                let radius = match c.word(0) {
                    1 => 0.0f32.to_bits(),
                    2 => 3.5f32.to_bits(),
                    _ => f32::NAN.to_bits(),
                };
                e.mem.set_u32(bound + 0xc, radius);
                e.mem.set_u32(this + 0x20, bound);
            }
            let strings = e.mem.alloc(0x10);
            e.mem.set_u16(strings + 8, 1);
            e.mem.set_u16(strings + 0xa, 0);
            e.mem.set_u16(strings + 0xe, 3);
            vec![this, strings]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a5_ebe0,
        node::child_array_insert_at(Ptr, u32, Ptr) -> u32
    ))
    .family(&NIMAIN)
    .goes_by_address(&[CHILD_ARRAY_SET_SIZE, CHILD_ARRAY_SET_AT])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 3]), Input::Of(&[0, 1])])
    .setup(|e, c| {
        sync_doubles(e);
        let vt = make_child_vtable(e);
        let ch0 = e.mem.alloc(8);
        let ch1 = e.mem.alloc(8);
        e.mem.set_u32(ch0, vt);
        e.mem.set_u32(ch0 + 4, 2);
        e.mem.set_u32(ch1, vt);
        e.mem.set_u32(ch1 + 4, 1);
        e.register(CHILD_ARRAY_SET_SIZE, |e, a| {
            let new_cap = a[1];
            let new_base = e.mem.alloc(new_cap * 4);
            let old_base = e.mem.u32(a[0] + 4);
            let old_size = u32::from(e.mem.u16(a[0] + 0xa));
            for i in 0..old_size {
                let v = e.mem.u32(old_base + 4 * i);
                e.mem.set_u32(new_base + 4 * i, v);
            }
            e.mem.set_u32(a[0] + 4, new_base);
            e.mem.set_u16(a[0] + 8, new_cap as u16);
            Ret::default()
        });
        e.register(CHILD_ARRAY_SET_AT, |e, a| {
            let base = e.mem.u32(a[0] + 4);
            let val = e.mem.u32(a[2]);
            e.mem.set_u32(base + 4 * a[1], val);
            let sz = u32::from(e.mem.u16(a[0] + 0xa));
            if a[1] >= sz {
                e.mem.set_u16(a[0] + 0xa, (a[1] + 1) as u16);
            }
            Ret::default()
        });
        let arr = e.mem.alloc(0x10);
        let base = e.mem.alloc(8);
        e.mem.set_u32(base, ch0);
        e.mem.set_u32(base + 4, 0);
        e.mem.set_u32(arr + 4, base);
        e.mem.set_u16(arr + 8, 2);
        e.mem.set_u16(arr + 0xa, 2);
        e.mem.set_u16(arr + 0xe, 2);
        let elem = e.mem.alloc(4);
        e.mem.set_u32(elem, if c.word(1) == 0 { 0 } else { ch1 });
        vec![arr, c.word(0), elem]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a5_edc0, node::insert_child_at(Ptr, u32, u32)))
        .family(&NIMAIN)
        .goes_by_address(&[AV_ATTACH_PARENT, CHILD_ARRAY_SET_SIZE, CHILD_ARRAY_SET_AT])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            sync_doubles(e);
            let vt = make_child_vtable(e);
            e.register(AV_ATTACH_PARENT, |_, _| Ret::default());
            e.register(CHILD_ARRAY_SET_SIZE, |e, a| {
                let new_base = e.mem.alloc(a[1] * 4);
                e.mem.set_u32(a[0] + 4, new_base);
                e.mem.set_u16(a[0] + 8, a[1] as u16);
                Ret::default()
            });
            e.register(CHILD_ARRAY_SET_AT, |e, a| {
                let base = e.mem.u32(a[0] + 4);
                let val = e.mem.u32(a[2]);
                e.mem.set_u32(base + 4 * a[1], val);
                Ret::default()
            });
            let this = e.mem.alloc(0xac);
            attach_children(e, this, &[0, 0]);
            let ch = e.mem.alloc(8);
            e.mem.set_u32(ch, vt);
            e.mem.set_u32(ch + 4, 1);
            vec![this, 1, if c.word(0) == 0 { 0 } else { ch }]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a5_efa0, node::create_clone(Ptr, u32) -> u32))
        .family(&NIMAIN)
        .goes_by_address(&[NI_ALLOCATE, AV_CONSTRUCT, AV_COPY_MEMBERS])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            let vt = make_child_vtable(e);
            e.map(0x0109_b000, 0x1000);
            e.mem.set_u32(0x0109_b5ac + 0xf8, FAKE_NODE_SET_AT);
            let ok = c.word(0) != 0;
            e.register_double(NI_ALLOCATE, move |e, a| {
                if ok { e.mem.alloc(a[0]) } else { 0 }.into_ret()
            });
            e.register(AV_CONSTRUCT, |_, a| a[0].into_ret());
            e.register(AV_COPY_MEMBERS, |_, _| Ret::default());
            let this = e.mem.alloc(0xac);
            if ok {
                let ch = e.mem.alloc(8);
                e.mem.set_u32(ch, vt);
                attach_children(e, this, &[ch]);
            }
            vec![this, 0x9000]
        })
        .run()
        .assert_same();
}
