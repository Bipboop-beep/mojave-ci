//! Differential tests for `gamebryo-045` `NiPSysMeshEmitter` lifecycle, arrays, streaming,
//! viewer strings, vertex skinning and skinned vertex/face/edge emission (27 functions).

use super::cp9_support::*;
use super::*;
use crate::configure::Configure;
use engine_typed::particles::mesh_emitter_ops;

fn build_ref_object(e: &mut Engine, ref_count: u32) -> u32 {
    let (obj, _) = make_vtable_object(e, 0xc0, 0);
    e.mem.set_u32(obj + 4, ref_count);
    obj
}

fn build_skinned_mesh_fixture(
    e: &mut Engine,
    with_normals: bool,
    with_palette: bool,
    bones_per_vertex: u16,
    triangles: u16,
    strip: bool,
) -> (u32, u32, u32, u32, u32) {
    let emitter = e.mem.alloc(0x88);
    let target = e.mem.alloc(0x110);
    let id_rot = [
        1.0f32.to_bits(),
        0,
        0,
        0,
        1.0f32.to_bits(),
        0,
        0,
        0,
        1.0f32.to_bits(),
    ];
    words(e, target + 0x68, &id_rot);
    e.mem.set_u32(target + 0x98, 1.0f32.to_bits());
    e.mem.set_u32(emitter + 0x10, target);
    e.mem.set_u32(emitter + 0x18, 2.0f32.to_bits());
    e.mem.set_u32(emitter + 0x1c, 0.5f32.to_bits());
    words(e, emitter + 0x7c, &[ONE, 0, 0]);

    let (geom, gvt) = make_vtable_object(e, 0xe0, 0);
    set_slot_answer(e, gvt, 0x1c, 1);
    words(e, geom + 0x68, &id_rot);
    e.mem.set_u32(geom + 0x98, 1.0f32.to_bits());

    let model_data = e.mem.alloc(0x40);
    let verts = e.mem.alloc(4 * 12);
    let norms = e.mem.alloc(4 * 12);
    for i in 0..4u32 {
        let base = i as f32 + 1.0;
        words(
            e,
            verts + 12 * i,
            &[
                (base * 0.333_333_34).to_bits(),
                (-base * 0.7).to_bits(),
                (base * 1.125).to_bits(),
            ],
        );
        words(
            e,
            norms + 12 * i,
            &[
                (0.25 * base).to_bits(),
                (0.5 * base).to_bits(),
                (0.75 * base).to_bits(),
            ],
        );
    }
    e.mem.set_u32(model_data + 0x20, verts);
    if with_normals {
        e.mem.set_u32(model_data + 0x24, norms);
    }
    e.mem.set_u32(geom + 0xb8, model_data);

    let skin = e.mem.alloc(0x20);
    let skin_data = e.mem.alloc(0x50);
    words(e, skin_data + 0x0c, &id_rot);
    e.mem.set_u32(skin_data + 0x3c, 1.0f32.to_bits());
    let bone_data = e.mem.alloc(2 * 0x4c);
    for b in 0..2u32 {
        let at = bone_data + b * 0x4c;
        words(e, at, &id_rot);
        words(
            e,
            at + 0x24,
            &[
                (0.5 + b as f32).to_bits(),
                (-0.25f32).to_bits(),
                (0.75f32).to_bits(),
            ],
        );
        e.mem.set_u32(at + 0x30, (1.0 + 0.25 * b as f32).to_bits());
    }
    e.mem.set_u32(skin_data + 0x40, bone_data);
    e.mem.set_u32(skin + 8, skin_data);

    let root = e.mem.alloc(0xa0);
    words(e, root + 0x68, &id_rot);
    e.mem.set_u32(root + 0x98, 1.0f32.to_bits());
    e.mem.set_u32(skin + 0x10, root);

    let bone_nodes = e.mem.alloc(8);
    for b in 0..2u32 {
        let node = e.mem.alloc(0xa0);
        words(e, node + 0x68, &id_rot);
        e.mem.set_u32(node + 0x98, 1.0f32.to_bits());
        e.mem.set_u32(bone_nodes + 4 * b, node);
    }
    e.mem.set_u32(skin + 0x14, bone_nodes);
    e.mem.set_u32(geom + 0xbc, skin);

    let partitions = e.mem.alloc(0x10);
    let entry = e.mem.alloc(0x2c);
    let bones = e.mem.alloc(8);
    e.mem.set_u16(bones, 0);
    e.mem.set_u16(bones + 2, 1);
    let weights = e.mem.alloc(4 * 16);
    for v in 0..4u32 {
        words(
            e,
            weights + v * 16,
            &[
                0.6f32.to_bits(),
                0.4f32.to_bits(),
                0.0f32.to_bits(),
                0.0f32.to_bits(),
            ],
        );
    }
    let vmap = e.mem.alloc(8);
    for v in 0..4u16 {
        e.mem.set_u16(vmap + 2 * u32::from(v), v);
    }
    let palette = if with_palette {
        let p = e.mem.alloc(16);
        for v in 0..4u32 {
            e.mem.set_u8(p + v * 2, 1);
            e.mem.set_u8(p + v * 2 + 1, 0);
        }
        p
    } else {
        0
    };
    let tris = e.mem.alloc(12);
    for (idx, val) in [0u16, 1, 2, 1, 2, 3].into_iter().enumerate() {
        e.mem.set_u16(tris + 2 * idx as u32, val);
    }
    e.mem.set_u32(entry + 4, bones);
    e.mem.set_u32(entry + 8, weights);
    e.mem.set_u32(entry + 0x0c, vmap);
    e.mem.set_u32(entry + 0x10, palette);
    e.mem.set_u32(entry + 0x14, tris);
    e.mem.set_u16(entry + 0x1c, 4);
    e.mem.set_u16(entry + 0x1e, triangles);
    e.mem.set_u16(entry + 0x22, u16::from(strip));
    e.mem.set_u16(entry + 0x24, bones_per_vertex);
    e.mem.set_u16(partitions + 8, 1);
    e.mem.set_u32(partitions + 0x0c, entry);

    let skinned = e.mem.alloc(0x10);
    e.mem.set_u32(skinned + 8, partitions);
    (emitter, skinned, geom, skin, entry)
}

#[test]
fn gamebryo_045_mesh_emitter_arrays_and_lifecycle_match_translation() {
    Diff::new(entry!(0x00c1_f4f0, mesh_emitter_ops::get_rtti() -> Ptr))
        .with(cp9_diff)
        .inputs(&[])
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00c1_cf20,
        mesh_emitter_ops::skinned_data_construct(Ptr) -> Ptr
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[1])])
    .setup(|e, _| {
        setup_cp9_world(e);
        vec![e.mem.alloc(0x0c)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c1_d660,
        mesh_emitter_ops::skinned_data_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_cp9_world(e);
        let obj = e.mem.alloc(0x0c);
        if c.word(1) != 0 {
            let part = build_ref_object(e, c.word(1));
            e.mem.set_u32(obj + 8, part);
        }
        vec![obj, c.word(0)]
    })
    .run()
    .assert_same();

    let configure = |diff: Diff| {
        cp9_diff(diff)
            .inputs(&[Input::Of(&[0, 3, 0x3fff_ffff, 0x4000_0000]), Input::Flag])
            .setup(|e, c| {
                setup_cp9_world(e);
                e.mem.set_u32(CP9_SCRATCH + 4, c.word(1));
                vec![c.word(0)]
            })
    };
    Diff::new(entry!(0x00c1_d740, mesh_emitter_ops::alloc_geom_array_elements(u32) -> Ptr))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c1_d790, mesh_emitter_ops::alloc_ref_array_elements(u32) -> Ptr))
        .with(configure)
        .run()
        .assert_same();

    let configure = |diff: Diff| {
        cp9_diff(diff)
            .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Flag])
            .setup(|e, c| {
                setup_cp9_world(e);
                let arr = e.mem.alloc(0x10);
                let buf = e.mem.alloc(16);
                let existing = build_ref_object(e, 1);
                let incoming = build_ref_object(e, 2);
                e.mem.set_u32(buf, existing);
                e.mem.set_u32(arr + 4, buf);
                e.mem.set_u16(arr + 8, 4);
                e.mem.set_u16(arr + 0x0a, 2);
                e.mem.set_u16(arr + 0x0c, 1);
                let slot = e.mem.alloc(4);
                let (index, val) = match c.word(0) {
                    0 => (2, incoming),
                    1 => (2, 0),
                    2 => (0, 0),
                    3 => (1, incoming),
                    _ => (0, incoming),
                };
                if c.word(1) != 0 {
                    e.mem.set_u32(0x0120_24f4, 1);
                    e.mem.set_u32(0x0120_24fc, 1);
                }
                e.mem.set_u32(slot, val);
                vec![arr, index, slot]
            })
    };
    Diff::new(entry!(
        0x00c1_d7e0,
        mesh_emitter_ops::geom_array_set_at(Ptr, u32, Ptr)
    ))
    .with(configure)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c1_d8b0,
        mesh_emitter_ops::skinned_array_set_at(Ptr, u32, Ptr)
    ))
    .with(configure)
    .run()
    .assert_same();

    let configure = |diff: Diff| {
        cp9_diff(diff).inputs(&[Input::Of(&[0, 1])]).setup(|e, c| {
            setup_cp9_world(e);
            let arr = e.mem.alloc(0x10);
            e.mem.set_u32(arr + 4, 0x5555);
            vec![arr, c.word(0)]
        })
    };
    Diff::new(entry!(0x00c1_d980, mesh_emitter_ops::geom_array_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with(configure).run().assert_same();
    Diff::new(entry!(0x00c1_d9b0, mesh_emitter_ops::skinned_array_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with(configure).run().assert_same();

    Diff::new(entry!(
        0x00c1_e9a0,
        mesh_emitter_ops::geom_array_set_size(Ptr, u32)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1, 2, 4])])
    .setup(|e, c| {
        setup_cp9_world(e);
        let arr = e.mem.alloc(0x10);
        let buf = e.mem.alloc(8);
        let o0 = build_ref_object(e, 2);
        let o1 = build_ref_object(e, 1);
        e.mem.set_u32(buf, o0);
        e.mem.set_u32(buf + 4, o1);
        e.mem.set_u32(arr + 4, buf);
        e.mem.set_u16(arr + 8, 2);
        e.mem.set_u16(arr + 0x0a, 2);
        e.mem.set_u16(arr + 0x0c, 2);
        vec![arr, c.word(0)]
    })
    .run()
    .assert_same();

    let configure = |diff: Diff| {
        cp9_diff(diff)
            .inputs(&[Input::Of(&[0, 1, 2, 3])])
            .setup(|e, c| {
                setup_cp9_world(e);
                let arr = e.mem.alloc(0x10);
                let buf = e.mem.alloc(16);
                let o0 = build_ref_object(e, 2);
                let incoming = build_ref_object(e, 2);
                e.mem.set_u32(arr + 4, buf);
                e.mem.set_u16(arr + 0x0e, 2);
                let slot = e.mem.alloc(4);
                match c.word(0) {
                    0 => e.mem.set_u32(slot, 0),
                    1 => {
                        e.mem.set_u32(buf, o0);
                        e.mem.set_u16(arr + 8, 3);
                        e.mem.set_u16(arr + 0x0a, 2);
                        e.mem.set_u16(arr + 0x0c, 1);
                        e.mem.set_u32(slot, incoming);
                    }
                    2 => {
                        e.mem.set_u32(buf, o0);
                        e.mem.set_u16(arr + 8, 3);
                        e.mem.set_u16(arr + 0x0a, 1);
                        e.mem.set_u16(arr + 0x0c, 1);
                        e.mem.set_u32(slot, incoming);
                    }
                    _ => {
                        e.mem.set_u32(buf, o0);
                        e.mem.set_u16(arr + 8, 1);
                        e.mem.set_u16(arr + 0x0a, 1);
                        e.mem.set_u16(arr + 0x0c, 1);
                        e.mem.set_u32(slot, incoming);
                    }
                }
                vec![arr, slot]
            })
    };
    Diff::new(entry!(0x00c1_f360, mesh_emitter_ops::geom_array_add_first_empty(Ptr, Ptr) -> u32))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00c1_f420, mesh_emitter_ops::skinned_array_add_first_empty(Ptr, Ptr) -> u32),
    )
    .with(configure)
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c1_f500,
        mesh_emitter_ops::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        setup_cp9_world(e);
        let m = e.mem.alloc(0x88);
        e.mem.set_u32(m + 0x58, 0x1111);
        e.mem.set_u32(m + 0x68, 0x2222);
        vec![m, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00c1_f550, mesh_emitter_ops::construct(Ptr) -> Ptr))
        .with(cp9_diff)
        .inputs(&[Input::Of(&[1])])
        .setup(|e, _| {
            setup_cp9_world(e);
            vec![e.mem.alloc(0x88)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c1_f970, mesh_emitter_ops::factory() -> Ptr))
        .with(cp9_diff)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            setup_cp9_world(e);
            e.mem.set_u32(CP9_SCRATCH, c.word(0));
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00c1_f790,
        mesh_emitter_ops::add_geometry_emitter(Ptr, Ptr)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        setup_cp9_world(e);
        let m = e.mem.alloc(0x88);
        let gbuf = e.mem.alloc(16);
        let sbuf = e.mem.alloc(16);
        e.mem.set_u32(m + 0x58, gbuf);
        e.mem.set_u16(m + 0x5c, 4);
        e.mem.set_u16(m + 0x62, 2);
        e.mem.set_u32(m + 0x68, sbuf);
        e.mem.set_u16(m + 0x6c, 4);
        e.mem.set_u16(m + 0x72, 1);
        let mode = c.word(0);
        if mode == 0 {
            return vec![m, 0];
        }
        let (geom, _) = make_vtable_object(e, 0xe0, 0);
        e.mem.set_u32(geom + 4, 2);
        let gdata = e.mem.alloc(0x40);
        e.mem.set_u8(gdata + 0x38, 0x04);
        e.mem.set_u32(geom + 0xb8, gdata);
        if mode >= 2 {
            let skin = e.mem.alloc(0x20);
            if mode == 3 {
                e.mem.set_u32(skin + 0x0c, 0x7777);
            }
            e.mem.set_u32(geom + 0xbc, skin);
        }
        if mode == 4 {
            e.mem.set_u32(CP9_SCRATCH, 1);
        }
        vec![m, geom]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c1_f880,
        mesh_emitter_ops::create_clone(Ptr, Ptr) -> Ptr
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag])
    .expect_stops(|c| c.word(0) != 0)
    .setup(|e, c| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH, c.word(0));
        let m = e.mem.alloc(0x88);
        e.mem.set_u16(m + 0x5e, 2);
        e.mem.set_u32(m + 0x74, 1);
        e.mem.set_u32(m + 0x78, 3);
        words(e, m + 0x7c, &[ONE, HALF, TWO]);
        vec![m, e.mem.alloc(0x20)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c1_f8f0,
        mesh_emitter_ops::process_clone(Ptr, Ptr)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_cp9_world(e);
        let m = e.mem.alloc(0x88);
        let clone = e.mem.alloc(0x88);
        let c_gbuf = e.mem.alloc(16);
        let c_sbuf = e.mem.alloc(16);
        e.mem.set_u32(clone + 0x58, c_gbuf);
        e.mem.set_u16(clone + 0x5c, 4);
        e.mem.set_u32(clone + 0x68, c_sbuf);
        e.mem.set_u16(clone + 0x6c, 4);
        let g0 = build_ref_object(e, 2);
        let gbuf = e.mem.alloc(8);
        e.mem.set_u32(gbuf, g0);
        e.mem.set_u32(m + 0x58, gbuf);
        e.mem.set_u16(m + 0x60, 2);
        let process = e.mem.alloc(0x10);
        e.mem.set_u32(process, 0x3333);
        let found = c.word(0);
        let mapped_geom = build_ref_object(e, 2);
        e.mem.set_u32(CP9_SCRATCH + 0x10, found);
        e.mem.set_u32(CP9_SCRATCH + 0x14, clone);
        e.mem.set_u32(CP9_SCRATCH + 0x20, mapped_geom);
        e.register(0x00a5_3c30, |e, a| {
            let key = a[1];
            let first_clone = e.mem.u32(CP9_SCRATCH + 0x14);
            let mapped = e.mem.u32(CP9_SCRATCH + 0x20);
            let found_flag = e.mem.u32(CP9_SCRATCH + 0x10);
            if e.mem.u32(a[2]) == 0 {
                e.mem.set_u32(a[2], first_clone);
                ret_u32(1)
            } else if found_flag != 0 {
                e.mem.set_u32(a[2], mapped);
                ret_u32(1)
            } else {
                e.mem.set_u32(a[2], key);
                ret_u32(0)
            }
        });
        vec![m, process]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00c1_f990, mesh_emitter_ops::link_object(Ptr, Ptr)))
        .with(cp9_diff)
        .inputs(&[Input::Of(&[0, 2])])
        .setup(|e, c| {
            setup_cp9_world(e);
            let m = e.mem.alloc(0x88);
            let sbuf = e.mem.alloc(16);
            e.mem.set_u32(m + 0x68, sbuf);
            e.mem.set_u16(m + 0x6c, 4);
            e.mem.set_u16(m + 0x62, 2);
            let g0 = build_ref_object(e, 2);
            let g1 = build_ref_object(e, 2);
            e.mem.set_u32(CP9_SCRATCH + 0x18, c.word(0));
            e.mem.set_u32(CP9_SCRATCH + 0x20, g0);
            e.mem.set_u32(CP9_SCRATCH + 0x24, g1);
            vec![m, make_stream(e, 0x1401_0001, &[])]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c1_d6b0, mesh_emitter_ops::is_equal(Ptr, Ptr) -> bool))
        .with(cp9_diff)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
        .setup(|e, c| {
            setup_cp9_world(e);
            let mode = c.word(0);
            e.mem.set_u32(CP9_SCRATCH + 8, u32::from(mode != 0));
            e.mem.set_u32(CP9_SCRATCH + 0x34, u32::from(mode == 7));
            let a = e.mem.alloc(0x88);
            let b = e.mem.alloc(0x88);
            let (ga, gavt) = make_vtable_object(e, 0x20, u32::from(mode != 4));
            set_slot_answer(e, gavt, 0x5c, u32::from(mode != 4));
            let (gb, _) = make_vtable_object(e, 0x20, 1);
            let abuf = e.mem.alloc(8);
            let bbuf = e.mem.alloc(8);
            e.mem.set_u32(abuf, ga);
            e.mem.set_u32(bbuf, if mode == 3 { 0 } else { gb });
            e.mem.set_u32(a + 0x58, abuf);
            e.mem.set_u32(b + 0x58, bbuf);
            e.mem.set_u16(a + 0x5e, 2);
            e.mem.set_u16(b + 0x5e, if mode == 2 { 1 } else { 2 });
            if mode == 5 {
                e.mem.set_u32(b + 0x74, 2);
            }
            if mode == 6 {
                e.mem.set_u32(b + 0x78, 3);
            }
            vec![a, b]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c1_e850, mesh_emitter_ops::load_binary(Ptr, Ptr)))
        .with(cp9_diff)
        .inputs(&[Input::Of(&[1])])
        .setup(|e, _| {
            setup_cp9_world(e);
            let stream = make_stream(e, 0x1401_0001, &[1, 1, ONE, HALF, 0, 0, 1, 3]);
            vec![e.mem.alloc(0x88), stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c1_e8e0, mesh_emitter_ops::save_binary(Ptr, Ptr)))
        .with(cp9_diff)
        .inputs(&[Input::Of(&[1])])
        .setup(|e, _| {
            setup_cp9_world(e);
            let m = e.mem.alloc(0x88);
            let gbuf = e.mem.alloc(8);
            e.mem.set_u32(gbuf, 0x1111);
            e.mem.set_u32(gbuf + 4, 0);
            e.mem.set_u32(m + 0x58, gbuf);
            e.mem.set_u16(m + 0x5e, 2);
            e.mem.set_u32(m + 0x74, 1);
            e.mem.set_u32(m + 0x78, 2);
            vec![m, make_stream(e, 0x1401_0001, &[])]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00c1_f050,
        mesh_emitter_ops::get_viewer_strings(Ptr, Ptr)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, c| {
        setup_cp9_world(e);
        let m = e.mem.alloc(0x88);
        let g = e.mem.alloc(0x20);
        e.mem.set_u32(g + 8, 0x0abc_3333);
        let gbuf = e.mem.alloc(8);
        e.mem.set_u32(gbuf, g);
        e.mem.set_u32(m + 0x58, gbuf);
        e.mem.set_u16(m + 0x60, 2);
        e.mem.set_u32(m + 0x78, c.word(0));
        e.mem.set_u32(m + 0x74, c.word(0) % 4);
        words(e, m + 0x7c, &[0x7f80_0001, HALF, TWO]);
        vec![m, make_viewer_strings(e, 2, 0, 4)]
    })
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
}

#[test]
fn gamebryo_045_mesh_emitter_skinning_and_emission_match_translation() {
    Diff::new(entry!(
        0x00c1_d230,
        mesh_emitter_ops::skin_vertex(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, u32)
    ))
    .with(cp9_float_diff)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        setup_cp9_world(e);
        let mode = c.word(0);
        let (emitter, _, geom, skin, entry) = build_skinned_mesh_fixture(
            e,
            mode != 1,
            mode == 2,
            if mode == 0 { 0 } else { 2 },
            2,
            false,
        );
        let pos = e.mem.alloc(12);
        let norm = e.mem.alloc(12);
        vec![emitter, pos, norm, geom, skin, entry, 1]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c1_dec0,
        mesh_emitter_ops::skinned_vertex_emit(Ptr, Ptr, Ptr, Ptr, Ptr) -> bool
    ))
    .with(cp9_float_diff)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, c| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH + 0x54, 10_000);
        let mode = c.word(0);
        let (emitter, skinned, geom, _, _) =
            build_skinned_mesh_fixture(e, mode != 5, false, 2, 2, false);
        e.mem.set_u32(emitter + 0x74, u32::from(mode == 4));
        let pos = e.mem.alloc(12);
        let vel = e.mem.alloc(12);
        words(e, vel, &[ONE, HALF, MINUS_ONE]);
        match mode {
            0 => vec![emitter, skinned, 0, pos, vel],
            1 => {
                e.mem.set_u32(skinned + 8, 0);
                vec![emitter, skinned, geom, pos, vel]
            }
            2 => {
                e.mem.set_u32(geom + 0xbc, 0);
                vec![emitter, skinned, geom, pos, vel]
            }
            _ => vec![emitter, skinned, geom, pos, vel],
        }
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c1_e080,
        mesh_emitter_ops::skinned_face_emit(Ptr, Ptr, Ptr, Ptr, Ptr) -> bool
    ))
    .with(cp9_float_diff)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .setup(|e, c| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH + 0x54, 12_345);
        let mode = c.word(0);
        let (emitter, skinned, geom, _, _) = build_skinned_mesh_fixture(
            e,
            true,
            mode == 5,
            2,
            if mode == 2 { 0 } else { 2 },
            mode == 6,
        );
        e.mem.set_u32(emitter + 0x78, if mode >= 5 { 3 } else { 1 });
        e.mem.set_u32(emitter + 0x74, u32::from(mode == 4));
        let pos = e.mem.alloc(12);
        let vel = e.mem.alloc(12);
        words(e, vel, &[ONE, HALF, MINUS_ONE]);
        match mode {
            0 => vec![emitter, skinned, 0, pos, vel],
            1 => {
                e.mem.set_u32(skinned + 8, 0);
                vec![emitter, skinned, geom, pos, vel]
            }
            3 => {
                e.mem.set_u32(geom + 0xbc, 0);
                vec![emitter, skinned, geom, pos, vel]
            }
            _ => vec![emitter, skinned, geom, pos, vel],
        }
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c1_e4e0,
        mesh_emitter_ops::skinned_edge_emit(Ptr, Ptr, Ptr, Ptr, Ptr) -> bool
    ))
    .with(cp9_float_diff)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .setup(|e, c| {
        setup_cp9_world(e);
        let mode = c.word(0);
        e.mem.set_u32(
            CP9_SCRATCH + 0x54,
            match mode {
                5 => 1,
                6 => 2,
                _ => 0,
            },
        );
        let (emitter, skinned, geom, _, _) =
            build_skinned_mesh_fixture(e, true, false, 2, if mode == 2 { 0 } else { 2 }, mode == 7);
        e.mem.set_u32(emitter + 0x78, if mode >= 6 { 4 } else { 2 });
        e.mem.set_u32(emitter + 0x74, u32::from(mode == 4));
        let pos = e.mem.alloc(12);
        let vel = e.mem.alloc(12);
        words(e, vel, &[ONE, HALF, MINUS_ONE]);
        match mode {
            0 => vec![emitter, skinned, 0, pos, vel],
            1 => {
                e.mem.set_u32(skinned + 8, 0);
                vec![emitter, skinned, geom, pos, vel]
            }
            3 => {
                e.mem.set_u32(geom + 0xbc, 0);
                vec![emitter, skinned, geom, pos, vel]
            }
            _ => vec![emitter, skinned, geom, pos, vel],
        }
    })
    .run()
    .assert_same();
}
