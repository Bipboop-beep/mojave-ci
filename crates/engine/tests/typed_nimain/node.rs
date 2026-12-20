//! Differential tests for `NiNode` (`00a5d940`..`00a5efa0`), including 24-bit vs 53-bit
//! rounding coverage on `ApplyTransform`.

use super::math_world::{
    all_viewer_doubles, make_pointer_map, make_rtti, make_stream, make_viewer_strings,
    object_world, register_stream_doubles, sync_doubles, with_cw, FAKE_STREAM_REG_OBJ,
    ROUNDING_BY_THREAD, WORKER_THREAD,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::cell_refs::CELL_REFS;
use engine_typed::nimain::{node, NIMAIN};
use engine_typed::scene::{value_node, SCENE};

const MATRIX_MULTIPLY: u32 = 0x0043_f8d0;
const MATRIX_TRANSPOSE_TIMES: u32 = 0x00a5_88a0;
const AV_CONSTRUCT: u32 = 0x00a5_aa20;
const AV_ATTACH_PARENT: u32 = 0x00a5_9d00;
const CLONE_MAP_LOOKUP: u32 = 0x00a5_3c30;
const STREAM_GET_OBJECT: u32 = 0x00a6_3430;
const STREAM_GET_COUNT: u32 = 0x00a6_3460;
const MATRIX_EQ: u32 = 0x004d_9ae0;
const POINT_DIFFERS: u32 = 0x0043_9090;
const CHILD_ARRAY_SET_SIZE: u32 = 0x0060_bef0;
const CHILD_ARRAY_SET_AT: u32 = 0x004b_0310;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
const NI_FREE: u32 = 0x00aa_10f0;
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
const FAKE_READ: u32 = 0x00ff_29c8;
const FAKE_RTTI_NODE: u32 = 0x00ff_29cc;
const FAKE_RTTI_OTHER: u32 = 0x00ff_29d0;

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
        .goes_by_address(&[0x00a5_3c30])
        .family(&NIMAIN)
        .family(&CELL_REFS)
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            let vt = make_child_vtable(e);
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
        .goes_by_address(&[0x00b5_7ea0, 0x00a5_3c30])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            object_world(e);
            let vt = make_child_vtable(e);
            let this = e.mem.alloc(0xac);
            let clone = e.mem.alloc(0xac);
            e.mem.set_u32(clone, vt);
            let ch = e.mem.alloc(8);
            e.mem.set_u32(ch, vt);
            if c.word(0) != 0 {
                attach_children(e, this, &[ch, 0]);
            }
            let cloning = e.mem.alloc(0x10);
            let pmap = make_pointer_map(e, &[]);
            e.mem.set_u32(cloning, pmap);
            e.mem.set_u32(cloning + 4, pmap);
            vec![this, clone, cloning]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a5_dce0, node::process_clone(Ptr, u32)))
        .goes_by_address(&[0x00a5_3c30])
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            let vt = make_child_vtable(e);
            e.register(CLONE_MAP_LOOKUP, |_, _| 1u32.into_ret());
            let pmap = make_pointer_map(e, &[]);
            let this = e.mem.alloc(0xac);
            let ch = e.mem.alloc(8);
            e.mem.set_u32(ch, vt);
            if c.word(0) != 0 {
                attach_children(e, this, &[0, ch]);
            }
            let cloning = e.mem.alloc(0x10);
            e.mem.set_u32(cloning, 0x7000);
            e.mem.set_u32(cloning + 4, pmap);
            vec![this, cloning]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a5_dd40, node::load_binary(Ptr, u32)))
        .goes_by_address(&[0x00a5_3c30])
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0x0020_0005, 0x0000_0005])])
        .setup(|e, c| {
            object_world(e);
            register_stream_doubles(e);
            let flags = c.word(0);
            let first = std::rc::Rc::new(std::cell::Cell::new(true));
            let f = first.clone();
            e.register_double(FAKE_READ, move |e, a| {
                if f.get() && a[2] == 4 {
                    f.set(false);
                    e.mem.set_u32(a[1], flags);
                }
                a[2].into_ret()
            });
            let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_STREAM_SAVE_LINK);
            e.mem.set_u32(stream + 4, 0x22);
            let this = e.mem.alloc(0xac);
            vec![this, stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a5_e5b0,
        node::register_streamables(Ptr, u32) -> bool
    ))
    .goes_by_address(&[0x00a5_3c30])
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        object_world(e);
        let vt = make_child_vtable(e);
        let ok = c.word(0);
        let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_STREAM_SAVE_LINK);
        e.register_double(FAKE_STREAM_REG_OBJ, move |_, _| ok.into_ret());
        let this = e.mem.alloc(0xac);
        let ch = e.mem.alloc(8);
        e.mem.set_u32(ch, vt);
        attach_children(e, this, &[ch, 0]);
        vec![this, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a5_e600, node::is_equal(Ptr, u32) -> bool))
        .family(&NIMAIN)
        .goes_by_address(&[NI_FREE, 0x00a5_3c30, MATRIX_EQ, POINT_DIFFERS])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
        .setup(|e, c| {
            object_world(e);
            let mode = c.word(0);
            let rtti_node = make_rtti(e, b"NiNode", 0);
            let rtti_other = make_rtti(e, b"Other", 0);
            e.register_double(FAKE_RTTI_NODE, move |_, _| rtti_node.into_ret());
            e.register_double(FAKE_RTTI_OTHER, move |_, _| rtti_other.into_ret());
            let vt = make_child_vtable(e);
            e.mem.set_u32(vt + 0x08, FAKE_RTTI_NODE);
            let vt_other = e.mem.alloc(0x100);
            e.mem.set_u32(vt_other + 0x08, FAKE_RTTI_OTHER);
            e.register(MATRIX_EQ, |_, _| 1u32.into_ret());
            e.register(POINT_DIFFERS, |_, _| 0u32.into_ret());
            e.register_double(FAKE_CHILD_EQ, move |_, _| u32::from(mode != 5).into_ret());
            let this = e.mem.alloc(0xac);
            let other = e.mem.alloc(0xac);
            e.mem.set_u32(this, vt);
            e.mem.set_u32(other, if mode == 0 { vt_other } else { vt });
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
        .goes_by_address(&[0x00a5_3c30])
        .family(&NIMAIN)
        .family(&SCENE)
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            object_world(e);
            register_stream_doubles(e);
            e.register(FAKE_WRITE, |_, a| a[2].into_ret());
            e.register(FAKE_STREAM_SAVE_LINK, |_, _| Ret::default());
            let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_STREAM_SAVE_LINK);
            e.mem.set_u32(stream + 4, 0x22);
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
        .family(&SCENE)
        .goes_by_address(&[CHILD_ARRAY_SET_SIZE])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 2]), Input::Of(&[0x0401_0007, 0x0401_0008])])
        .setup(|e, c| {
            object_world(e);
            let vt = make_child_vtable(e);
            e.register(CHILD_ARRAY_SET_SIZE, |_, _| Ret::default());
            let counts = std::rc::Rc::new(std::cell::Cell::new(0u32));
            let first = c.word(0);
            let cnt = counts.clone();
            e.register_double(STREAM_GET_COUNT, move |_, _| {
                let n = cnt.get();
                cnt.set(n + 1);
                match n {
                    0 | 1 => 0,
                    2 => first,
                    _ => 2,
                }
                .into_ret()
            });
            let linked_obj = e.mem.alloc(0x20);
            e.mem.set_u32(linked_obj, vt);
            e.mem.set_u32(linked_obj + 4, 2);
            let objs = std::rc::Rc::new(std::cell::Cell::new(0u32));
            let obj_cnt = objs.clone();
            e.register_double(STREAM_GET_OBJECT, move |_, _| {
                let n = obj_cnt.get();
                obj_cnt.set(n + 1);
                if n == 0 { 0 } else { linked_obj }.into_ret()
            });
            let this = e.mem.alloc(0xac);
            e.mem.set_u32(this, vt);
            let stream = make_stream(e, c.word(1), FAKE_READ, FAKE_WRITE, FAKE_STREAM_SAVE_LINK);
            vec![this, stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a5_ea70, node::get_viewer_strings(Ptr, u32)))
        .family(&NIMAIN)
        .goes_by_address(&[STRINGS_SET_AT, 0x00aa_1070])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            object_world(e);
            all_viewer_doubles(e);
            e.register(0x00aa_1070, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
            e.register(0x00a3_05b0, |_, _| 0u32.into_ret());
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
            let strings = make_viewer_strings(e, 1, 3);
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
        .goes_by_address(&[NI_ALLOCATE, AV_CONSTRUCT, 0x00b5_7ea0])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1])])
        .expect_stops(|c| c.word(0) == 0)
        .setup(|e, c| {
            object_world(e);
            let vt = make_child_vtable(e);
            e.mem.set_u32(0x0109_b5ac + 0xf8, FAKE_NODE_SET_AT);
            let ok = c.word(0) != 0;
            e.register_double(NI_ALLOCATE, move |e, a| {
                if ok { e.mem.alloc(a[0]) } else { 0 }.into_ret()
            });
            e.register(AV_CONSTRUCT, |_, a| a[0].into_ret());
            let this = e.mem.alloc(0xac);
            if ok {
                let ch = e.mem.alloc(8);
                e.mem.set_u32(ch, vt);
                attach_children(e, this, &[ch]);
            }
            let cloning = e.mem.alloc(0x10);
            let pmap = make_pointer_map(e, &[]);
            e.mem.set_u32(cloning, pmap);
            e.mem.set_u32(cloning + 4, pmap);
            vec![this, cloning]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a5_f030, node::create_object() -> u32))
        .family(&NIMAIN)
        .goes_by_address(&[NI_ALLOCATE, AV_CONSTRUCT])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            object_world(e);
            let ok = c.word(0) != 0;
            e.register_double(NI_ALLOCATE, move |e, a| {
                if ok { e.mem.alloc(a[0]) } else { 0 }.into_ret()
            });
            e.register(AV_CONSTRUCT, |_, a| a[0].into_ret());
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn value_node_streams() {
    use engine_core::typed::diff::Case;
    use engine_typed::anim_keys::ANIM_KEYS;
    let byte = |e: &mut Engine, c: &Case| {
        let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_STREAM_SAVE_LINK);
        let buffer = e.mem.alloc(4);
        e.mem.set_u32(buffer, 0x5566_77ab);
        for (callback, offset) in [(FAKE_READ, 0x24c), (FAKE_WRITE, 0x250)] {
            let channel = e.mem.u32(stream + offset);
            let done = c.word(0);
            e.register_double(callback, move |e, a| {
                assert_eq!(
                    [a[0], a[1], a[2], e.mem.u32(a[3]), a[4]],
                    [channel, buffer, 1, 1, 1]
                );
                if callback == FAKE_READ && done != 0 {
                    e.mem.set_u8(buffer, 0x19);
                }
                e.mem.set_u32(channel + 4, u32::MAX);
                done.into_ret()
            });
        }
        vec![stream, buffer]
    };
    Diff::new(entry!(0x00a2_9550, value_node::write_byte(Ptr, Ptr)))
        .family(&SCENE)
        .inputs(&[Input::Flag])
        .setup(byte)
        .run()
        .assert_same();
    Diff::new(entry!(0x00a6_43b0, value_node::read_byte(Ptr, Ptr)))
        .family(&SCENE)
        .inputs(&[Input::Flag])
        .setup(byte)
        .run()
        .assert_same();
    let channels = |e: &mut Engine, c: &Case| {
        object_world(e);
        register_stream_doubles(e);
        let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_STREAM_SAVE_LINK);
        e.mem.set_u32(stream + 4, c.word(0));
        e.register(FAKE_READ, |e, a| {
            if a[2] == 1 {
                e.mem.set_u8(a[1], 0x15);
            } else if a[2] == 4 {
                e.mem.set_u32(a[1], 0x1234);
            }
            a[2].into_ret()
        });
        e.register(FAKE_WRITE, |_, a| a[2].into_ret());
        e.register(FAKE_STREAM_SAVE_LINK, |_, _| Ret::default());
        e.register(STREAM_GET_COUNT, |_, _| 0u32.into_ret());
        e.register(STREAM_GET_OBJECT, |_, _| 0u32.into_ret());
        let ok = c.word(1);
        e.register_double(FAKE_STREAM_REG_OBJ, move |_, _| ok.into_ret());
        let this = e.mem.alloc(0xb8);
        e.mem.set_u32(this + 0xac, 0x7f80_0001);
        e.mem.set_u32(this + 0xb0, 0x8000_0042);
        vec![this, stream]
    };
    Diff::new(entry!(0x00c4_38a0, value_node::load(Ptr, Ptr)))
        .family(&SCENE)
        .family(&NIMAIN)
        .family(&ANIM_KEYS)
        .goes_by_address(&[CLONE_MAP_LOOKUP])
        .inputs(&[Input::Of(&[0x18, 0x19, 0x22]), Input::Flag])
        .setup(channels)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c4_3900, value_node::link(Ptr, Ptr)))
        .family(&SCENE)
        .family(&NIMAIN)
        .family(&ANIM_KEYS)
        .goes_by_address(&[CLONE_MAP_LOOKUP])
        .inputs(&[Input::Of(&[0x18, 0x19, 0x22]), Input::Flag])
        .setup(channels)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c4_3920, value_node::register(Ptr, Ptr) -> bool))
        .family(&SCENE)
        .family(&NIMAIN)
        .family(&ANIM_KEYS)
        .goes_by_address(&[CLONE_MAP_LOOKUP])
        .inputs(&[Input::Of(&[0x18, 0x19, 0x22]), Input::Flag])
        .setup(channels)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c4_3950, value_node::save(Ptr, Ptr)))
        .family(&SCENE)
        .family(&NIMAIN)
        .family(&ANIM_KEYS)
        .goes_by_address(&[CLONE_MAP_LOOKUP])
        .inputs(&[Input::Of(&[0x18, 0x19, 0x22]), Input::Flag])
        .setup(channels)
        .run()
        .assert_same();
}

#[test]
fn value_node_equality_and_viewer() {
    Diff::new(entry!(0x00c4_39b0, value_node::equal(Ptr, Ptr) -> bool))
        .family(&SCENE)
        .family(&NIMAIN)
        .goes_by_address(&[MATRIX_EQ, POINT_DIFFERS])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            object_world(e);
            let rtti = make_rtti(e, b"BSValueNode", 0);
            let vt = make_child_vtable(e);
            e.mem.set_u32(vt + 8, FAKE_RTTI_NODE);
            e.register_double(FAKE_RTTI_NODE, move |_, _| rtti.into_ret());
            let match_base = c.word(0) != 0;
            e.register_double(MATRIX_EQ, move |_, _| u32::from(match_base).into_ret());
            e.register(POINT_DIFFERS, |_, _| 0u32.into_ret());
            let this = e.mem.alloc(0xb8);
            let other = e.mem.alloc(0xb8);
            for n in [this, other] {
                e.mem.set_u32(n, vt);
                e.mem.set_u32(n + 0xb0, 0x8123_4567);
                e.mem.set_u8(n + 0xac, 0xa2);
            }
            match c.word(0) {
                1 => e.mem.set_u32(other + 0xb0, 0x8123_4566),
                2 => e.mem.set_u8(other + 0xac, 0x22),
                _ => {}
            }
            vec![this, other]
        })
        .goes_by_address(&[0x00aa_10f0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c4_3ab0, value_node::viewer(Ptr, Ptr)))
        .family(&NIMAIN)
        .family(&SCENE)
        .goes_by_address(&[STRINGS_SET_AT, 0x00aa_1070, 0x0096_a610])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            object_world(e);
            all_viewer_doubles(e);
            for page in [0x0120_2000, 0x010c_1000, 0x0102_f000] {
                e.map(page, 0x1000);
            }
            e.mem.set_u32(0x0120_2de8, 0x5151_0010);
            let this = e.mem.alloc(0xb8);
            e.mem.set_u32(this + 0xb0, 0x8000_0002);
            e.mem.set_u32(this + 0xac, c.word(0));
            vec![this, make_viewer_strings(e, 8, 2)]
        })
        .run()
        .assert_same();
}

#[test]
fn particle_manager_viewer() {
    use engine_typed::particles::{manager, PARTICLES};
    Diff::new(entry!(0x00c5_1570, manager::viewer(Ptr, Ptr)))
        .family(&PARTICLES)
        .family(&NIMAIN)
        .goes_by_address(&[STRINGS_SET_AT, 0x00aa_1070])
        .setup(|e, _| {
            object_world(e);
            all_viewer_doubles(e);
            e.register(0x00aa_1070, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
            e.register(0x00a3_05b0, |_, _| 0u32.into_ret());
            vec![e.mem.alloc(0xb8), make_viewer_strings(e, 3, 2)]
        })
        .run()
        .assert_same();
}
