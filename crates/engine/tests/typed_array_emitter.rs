//! Exercise array emitter slots, object selection and stream forwarding at both precisions.
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::types::NiTArray;
use engine_typed::particles::{array_emitter, PARTICLES};

// These other families have their own direct-call tests. Keep their calls by
// address here so the fixtures can supply deterministic random draws and allocations.
const EXTERNAL: &[u32] = &[
    0x00a5_3c30,
    0x00ec_adb8,
    0x00aa_13e0,
    0x00aa_1460,
    0x00a7_b300,
    0x00ec_6130,
    0x00ec_658f,
    0x00aa_1070,
    0x00aa_10f0,
    0x0045_bb20,
    0x004a_4c90,
    0x004b_4500,
    0x0043_9ef0,
    0x0043_9e90,
    0x0045_7990,
    0x0043_9180,
    0x006e_5cc0,
    0x0096_a610,
    0x00a5_bdd0,
    0x00a5_9c60,
    0x00a5_d2f0,
    0x00a5_d3a0,
    0x00a5_d3d0,
    0x00a5_d430,
    0x00a5_d450,
    0x00a5_d470,
    0x00a5_d610,
    0x00a5_d6e0,
    0x00a6_3430,
    0x00a6_41f0,
    0x00a6_45b0,
    0x00a6_9720,
    0x00a6_9800,
    0x00a6_98a0,
    0x00a7_d370,
    0x00a7_d510,
    0x00a7_d550,
    0x00a8_9af0,
    0x0096_ae90,
];

struct World {
    em: u32,
    ctx: u32,
    dst: u32,
    arr: u32,
    slot: u32,
    out: u32,
    pos: u32,
    vel: u32,
    obj: u32,
    kind: u32,
}

fn store_string(e: &mut Engine, array: u32, index: u16, slot: u32) {
    assert!(index < e.mem.u16(array + 8));
    let base = e.mem.u32(array + 4);
    e.mem.set_u32(base + 4 * u32::from(index), e.mem.u32(slot));
    e.mem.set_u16(array + 10, index + 1);
}

fn setup(e: &mut Engine, c: &Case) -> World {
    let kind = c.word(0);
    let populated = c.word(1) != 0;
    let em = e.mem.alloc(0x100);
    let ctx = e.mem.alloc(0x260);
    let dst = e.mem.alloc(0x100);
    let arr = em + 0x5c;
    let base = e.mem.alloc(31 * 4);
    let obj = e.mem.alloc(0x100);
    let table = e.mem.alloc(0x100);
    let slot = e.mem.alloc(4);
    let out = e.mem.alloc(4);
    let pos = e.mem.alloc(12);
    let vel = e.mem.alloc(12);
    e.mem.set_u32(em + 0x58, kind);
    // A node with one missing child and one leaf exercises reverse traversal.
    let children = e.mem.alloc(8);
    let child = e.mem.alloc(0x100);
    let leaf_table = e.mem.alloc(0x20);
    e.mem.set_u32(child, leaf_table);
    e.mem.set_u32(child + 4, 1);
    e.mem.set_u32(leaf_table + 12, 0x00ff_3010);
    e.mem.set_u32(leaf_table + 24, 0x00ff_3000);
    e.mem.set_u32(children + 4, child);
    e.mem.set_u32(obj + 0xa0, children);
    e.mem.set_u16(obj + 0xa6, 2);
    e.mem.set_u32(arr + 4, base);
    e.mem.set_u16(arr + 8, 4);
    e.mem.set_u16(arr + 14, 2);
    e.mem.set_u32(obj, table);
    e.mem.set_u32(obj + 4, 5);
    e.mem.set_f32(obj + 0x8c, 2.25);
    e.mem.set_f32(obj + 0x98, 1.5);
    e.mem.set_u32(table + 12, 0x00ff_3000);
    e.mem.set_u32(table + 24, 0x00ff_3010);
    e.register(0x00ff_3000, |_, a| a[0].into_ret());
    e.register(0x00ff_3010, |_, _| 0u32.into_ret());
    if populated {
        e.mem.set_u32(base, obj);
        e.mem.set_u32(base + 8, obj);
        e.mem.set_u16(arr + 10, 3);
        e.mem.set_u16(arr + 12, 2);
        e.mem.set_u32(slot, obj);
        e.mem.set_u32(em + 0x54, obj);
    }
    for page in [
        0x0120_4000,
        0x011f_4000,
        0x011a_9000,
        0x0109_b000,
        0x0102_9000,
        0x0101_2000,
    ] {
        e.map(page, 4096);
    }
    e.mem.set_f64(0x0102_9790, 32767.0);
    e.mem.set_f64(0x0101_2070, 1.0);
    e.mem.set_u32(0x0120_43c4, kind & 1);
    // Base class operations, stream and viewer calls, and allocator releases.
    for addr in [
        0x00a5_d2f0,
        0x00a5_d3a0,
        0x00a5_d3d0,
        0x00a5_d430,
        0x00a5_d450,
        0x00a5_d610,
        0x00a5_d6e0,
        0x00a6_41f0,
        0x00a6_45b0,
        0x00a6_4df0,
        0x00a6_4ea0,
        0x00a6_9720,
        0x00a6_9800,
        0x00a6_98a0,
        0x00a8_9af0,
        0x00a6_3430,
        0x004a_4c90,
        0x00aa_10f0,
        0x00aa_1460,
        0x00aa_4060,
        0x00ec_658f,
        0x00a5_9c60,
        0x00a7_d330,
        0x00a7_d370,
        0x00a7_d510,
        0x00a7_d550,
        0x00a7_d5e0,
        0x00ec_6130,
        0x0040_6d00,
        0x00a7_b300,
        0x00fd_f1c0,
        0x00fd_f1c4,
    ] {
        e.register(addr, |_, _| Ret::default());
    }
    e.map(0x0120_2000, 4096);
    e.mem.set_u32(ctx, table);
    let input = e.mem.alloc(0x10);
    let output = e.mem.alloc(0x10);
    e.mem.set_u32(input + 8, 0x00ff_3020);
    e.mem.set_u32(output + 0x0c, 0x00ff_3020);
    e.register(0x00ff_3020, |_, a| a[2].into_ret());
    e.mem.set_u32(ctx + 0x24c, input);
    e.mem.set_u32(ctx + 0x250, output);
    // Viewer strings use ctx as a NiTArray. Reserve space for the base
    // strings, the class and type, and one name per populated slot.
    let string_buf = e.mem.alloc(0x100);
    e.mem.set_u32(ctx + 4, string_buf);
    e.mem.set_u16(ctx + 8, 32);
    e.register(0x0096_ad30, |e, a| {
        e.mem.set_u16(a[0] + 8, a[1] as u16);
        Ret::default()
    });
    e.register(0x0096_ae90, |e, a| {
        let index = u16::try_from(a[1]).unwrap();
        store_string(e, a[0], index, a[2]);
        Ret::default()
    });
    e.register(0x0096_a610, |e, a| {
        let index = e.mem.u16(a[0] + 10);
        store_string(e, a[0], index, a[1]);
        Ret::default()
    });
    e.mem.set_u32(table + 0x30, 0x00ff_3010);
    e.register(0x00a5_d470, |_, _| true.into_ret());
    e.register_double(0x00a5_3c30, move |e, a| {
        let found = a[1] == em || (a[1] == obj && kind != 0);
        if found {
            e.mem.set_u32(a[2], if a[1] == em { dst } else { obj });
        }
        found.into_ret()
    });
    e.register_double(0x00a5_bdd0, move |_, _| {
        (if kind == 1 { obj } else { 0 }).into_ret()
    });
    e.register_double(0x00ec_adb8, move |_, _| {
        (if kind == 3 { 32767u32 } else { kind * 10922 }).into_ret()
    });
    // Give the geometry a real vertex buffer. A null geometry, vertices alone,
    // and vertices with normals take different paths.
    if populated {
        let data = e.mem.alloc(0x40);
        let vertices = e.mem.alloc(36);
        let normals = e.mem.alloc(36);
        e.mem.set_u32(obj + 0xb8, data);
        e.mem.set_u32(data, table);
        e.mem.set_u32(data + 0x20, vertices);
        if kind != 2 {
            e.mem.set_u32(data + 0x24, normals);
        }
        for i in 0..3 {
            e.mem
                .set_f32(vertices + 12 * i, [1.0, 2.0, 3.0][i as usize]);
            e.mem.set_f32(normals + 12 * i + 4, 1.0);
            e.mem.set_f32(obj + 0x68 + 16 * i, 1.0);
        }
        e.mem.set_f32(vel, 3.0);
        // The input velocity is (3, 0, 0). Keep the CRT square root outside this fixture.
        e.register(0x0045_7990, |e, a| e.mem.f32(a[0]).into_ret());
        e.mem.set_u32(table + 24, 0x00ff_3000);
        e.mem.set_u32(table + 0x90, 0x00ff_3020);
        e.register(0x00ff_3020, |_, _| 3u32.into_ret());
    }
    if kind >= 2 {
        let parent = e.mem.alloc(0x100);
        e.mem.set_f32(parent + 0x8c, -1.0);
        e.mem.set_u32(obj + 0x18, parent);
        if populated {
            e.mem.set_u32(em + 0x10, obj);
        }
    }
    e.register(0x00aa_1070, |e, a| e.mem.alloc(a[0].max(4)).into_ret());
    e.register(0x00aa_13e0, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register(0x00aa_3e40, |e, a| e.mem.alloc(a[1]).into_ret());
    e.register(0x006e_5cc0, |e, a| {
        e.mem.set_u32(a[0], e.mem.u32(a[1]));
        a[0].into_ret()
    });
    for (addr, delta) in [(0x00fd_f1c0, 1), (0x00fd_f1c4, u32::MAX)] {
        e.register_double(addr, move |e, a| {
            let v = e.mem.u32(a[0]).wrapping_add(delta);
            e.mem.set_u32(a[0], v);
            v.into_ret()
        });
    }
    World {
        em,
        ctx,
        dst,
        arr,
        slot,
        out,
        pos,
        vel,
        obj,
        kind,
    }
}

#[test]
fn construct() {
    Diff::new(entry!(0x00c6_1b10, array_emitter::construct(Ptr) -> Ptr))
        .family(&PARTICLES)
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(EXTERNAL)
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
        .setup(|e, c| {
            let World { em, .. } = setup(e, c);
            vec![em]
        })
        .goes_by_address(&[0x00a7_d330, 0x00a7_d5e0])
        .run()
        .assert_same();
}

#[test]
fn compute_volume_initial_position_and_velocity() {
    Diff::new(entry!(
        0x00c6_1ba0,
        array_emitter::compute_volume_initial_position_and_velocity(Ptr, u32, u32, u32)
    ))
    .family(&PARTICLES)
    .family(&engine_core::typed::leaf::LEAVES)
    .goes_by_address(EXTERNAL)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(|e, c| {
        let World { em, pos, vel, .. } = setup(e, c);
        vec![em, 0, pos, vel]
    })
    .goes_by_address(&[0x00a7_d330, 0x00a7_d5e0])
    .run()
    .assert_same();
}

#[test]
fn create_clone() {
    Diff::new(entry!(0x00c6_1bc0, array_emitter::create_clone(Ptr, u32) -> Ptr))
        .family(&PARTICLES)
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(EXTERNAL)
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
        .setup(|e, c| {
            let World { em, ctx, .. } = setup(e, c);
            vec![em, ctx]
        })
        .goes_by_address(&[0x00a7_d330, 0x00a7_d5e0])
        .run()
        .assert_same();
}

#[test]
fn copy_members() {
    Diff::new(entry!(
        0x00c6_1c50,
        array_emitter::copy_members(Ptr, Ptr, u32)
    ))
    .family(&PARTICLES)
    .family(&engine_core::typed::leaf::LEAVES)
    .goes_by_address(EXTERNAL)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(|e, c| {
        let World { em, dst, ctx, .. } = setup(e, c);
        vec![em, dst, ctx]
    })
    .goes_by_address(&[0x00a7_d330, 0x00a7_d5e0])
    .run()
    .assert_same();
}

#[test]
fn process_clone() {
    Diff::new(entry!(0x00c6_1cc0, array_emitter::process_clone(Ptr, u32)))
        .family(&PARTICLES)
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(EXTERNAL)
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
        .setup(|e, c| {
            let World { em, ctx, dst, .. } = setup(e, c);
            for offset in (0..16).step_by(4) {
                e.mem
                    .set_u32(dst + 0x5c + offset, e.mem.u32(em + 0x5c + offset));
            }
            let slots = e.mem.alloc(16);
            let source = e.mem.u32(em + 0x60);
            for offset in (0..16).step_by(4) {
                e.mem.set_u32(slots + offset, e.mem.u32(source + offset));
            }
            e.mem.set_u32(dst + 0x60, slots);
            vec![em, ctx]
        })
        .goes_by_address(&[0x00a7_d330, 0x00a7_d5e0])
        .run()
        .assert_same();
}

#[test]
fn create() {
    Diff::new(entry!(0x00c6_1e70, array_emitter::create() -> Ptr))
        .family(&PARTICLES)
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(EXTERNAL)
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
        .setup(|e, c| {
            setup(e, c);
            vec![]
        })
        .goes_by_address(&[0x00a7_d330, 0x00a7_d5e0])
        .run()
        .assert_same();
}

#[test]
fn load_binary() {
    Diff::new(entry!(0x00c6_1ef0, array_emitter::load_binary(Ptr, Ptr)))
        .family(&PARTICLES)
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(EXTERNAL)
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
        .setup(|e, c| {
            let World { em, ctx, .. } = setup(e, c);
            vec![em, ctx]
        })
        .goes_by_address(&[0x00a7_d330, 0x00a7_d5e0])
        .run()
        .assert_same();
}

#[test]
fn post_link_object() {
    Diff::new(entry!(
        0x00c6_1f30,
        array_emitter::post_link_object(Ptr, Ptr)
    ))
    .family(&PARTICLES)
    .family(&engine_core::typed::leaf::LEAVES)
    .goes_by_address(EXTERNAL)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(|e, c| {
        let World { em, ctx, .. } = setup(e, c);
        vec![em, ctx]
    })
    .goes_by_address(&[0x00a7_d330, 0x00a7_d5e0])
    .run()
    .assert_same();
}

#[test]
fn get_viewer_strings() {
    Diff::new(entry!(
        0x00c6_1fc0,
        array_emitter::get_viewer_strings(Ptr, Ptr)
    ))
    .family(&PARTICLES)
    .family(&engine_core::typed::leaf::LEAVES)
    .goes_by_address(EXTERNAL)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(|e, c| {
        let World { em, ctx, .. } = setup(e, c);
        vec![em, ctx]
    })
    .goes_by_address(&[0x00a7_d330, 0x00a7_d5e0])
    .run()
    .assert_same();
}

#[test]
fn get_viewer_string() {
    Diff::new(entry!(0x00c6_2090, array_emitter::get_viewer_string(Ptr, u32, u32) -> u32))
        .family(&PARTICLES)
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(EXTERNAL)
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
        .setup(|e, c| {
            let World { em, ctx, kind, .. } = setup(e, c);
            vec![em, ctx, kind]
        })
        .goes_by_address(&[0x00a7_d330, 0x00a7_d5e0])
        .run()
        .assert_same();
}

#[test]
fn setup_array() {
    Diff::new(entry!(0x00c6_2140, array_emitter::setup_array(Ptr)))
        .family(&PARTICLES)
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(EXTERNAL)
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
        .setup(|e, c| {
            let World { em, .. } = setup(e, c);
            vec![em]
        })
        .goes_by_address(&[0x00a7_d330, 0x00a7_d5e0])
        .run()
        .assert_same();
}

#[test]
fn set_object_pointers() {
    Diff::new(entry!(
        0x00c6_2200,
        array_emitter::set_object_pointers(Ptr, u32)
    ))
    .family(&PARTICLES)
    .family(&engine_core::typed::leaf::LEAVES)
    .goes_by_address(EXTERNAL)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(|e, c| {
        let World { em, obj, .. } = setup(e, c);
        vec![em, obj]
    })
    .goes_by_address(&[0x00a7_d330, 0x00a7_d5e0])
    .run()
    .assert_same();
}

#[test]
fn get_a_point() {
    Diff::new(entry!(
        0x00c6_2390,
        array_emitter::get_a_point(Ptr, u32, u32)
    ))
    .family(&PARTICLES)
    .family(&engine_core::typed::leaf::LEAVES)
    .goes_by_address(EXTERNAL)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(|e, c| {
        let World { em, pos, vel, .. } = setup(e, c);
        vec![em, pos, vel]
    })
    .goes_by_address(&[0x00a7_d330, 0x00a7_d5e0])
    .run()
    .assert_same();
}

#[test]
fn object_point() {
    Diff::new(entry!(
        0x00c6_2470,
        array_emitter::object_point(Ptr, u32, u32, u32)
    ))
    .family(&PARTICLES)
    .family(&engine_core::typed::leaf::LEAVES)
    .goes_by_address(EXTERNAL)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(|e, c| {
        let World {
            em, obj, pos, vel, ..
        } = setup(e, c);
        vec![em, obj, pos, vel]
    })
    .goes_by_address(&[0x00a7_d330, 0x00a7_d5e0])
    .run()
    .assert_same();
}

#[test]
fn vertex_point() {
    Diff::new(entry!(
        0x00c6_25f0,
        array_emitter::vertex_point(Ptr, u32, u32, u32)
    ))
    .family(&PARTICLES)
    .family(&engine_core::typed::leaf::LEAVES)
    .goes_by_address(EXTERNAL)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(|e, c| {
        let World {
            em, obj, pos, vel, ..
        } = setup(e, c);
        vec![em, obj, pos, vel]
    })
    .goes_by_address(&[0x00a7_d330, 0x00a7_d5e0])
    .run()
    .assert_same();
}

#[test]
fn set_emitter_obj() {
    Diff::new(entry!(
        0x00c6_27e0,
        array_emitter::set_emitter_obj(Ptr, u32)
    ))
    .family(&PARTICLES)
    .family(&engine_core::typed::leaf::LEAVES)
    .goes_by_address(EXTERNAL)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(|e, c| {
        let World { em, obj, .. } = setup(e, c);
        vec![em, obj]
    })
    .goes_by_address(&[0x00a7_d330, 0x00a7_d5e0])
    .run()
    .assert_same();
}

#[test]
fn scalar_deleting_destructor() {
    Diff::new(entry!(0x00c6_2800, array_emitter::scalar_deleting_destructor(Ptr, u32) -> Ptr))
        .family(&PARTICLES)
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(EXTERNAL)
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
        .setup(|e, c| {
            let World { em, kind, .. } = setup(e, c);
            vec![em, kind]
        })
        .goes_by_address(&[0x00a7_d330, 0x00a7_d5e0])
        .run()
        .assert_same();
}

#[test]
fn destroy_array() {
    Diff::new(entry!(
        0x00c6_2890,
        array_emitter::destroy_array(Ptr<NiTArray>)
    ))
    .family(&PARTICLES)
    .family(&engine_core::typed::leaf::LEAVES)
    .goes_by_address(EXTERNAL)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(|e, c| {
        let World { arr, .. } = setup(e, c);
        vec![arr]
    })
    .goes_by_address(&[0x00a7_d330, 0x00a7_d5e0])
    .run()
    .assert_same();
}

#[test]
fn resize_objects() {
    Diff::new(entry!(
        0x00c6_28c0,
        array_emitter::resize_objects(Ptr<NiTArray>, u32)
    ))
    .family(&PARTICLES)
    .family(&engine_core::typed::leaf::LEAVES)
    .goes_by_address(EXTERNAL)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(|e, c| {
        let World { arr, kind, .. } = setup(e, c);
        vec![arr, kind]
    })
    .goes_by_address(&[0x00a7_d330, 0x00a7_d5e0])
    .run()
    .assert_same();
}

#[test]
fn set_at() {
    Diff::new(entry!(
        0x00c6_2b90,
        array_emitter::set_at(Ptr<NiTArray>, u32, u32)
    ))
    .family(&PARTICLES)
    .family(&engine_core::typed::leaf::LEAVES)
    .goes_by_address(EXTERNAL)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(|e, c| {
        let World {
            arr, kind, slot, ..
        } = setup(e, c);
        vec![arr, kind, slot]
    })
    .goes_by_address(&[0x00a7_d330, 0x00a7_d5e0])
    .run()
    .assert_same();
}

#[test]
fn append() {
    Diff::new(entry!(
        0x00c6_2cc0,
        array_emitter::append(Ptr<NiTArray>, u32) -> u32
    ))
    .family(&PARTICLES)
    .family(&engine_core::typed::leaf::LEAVES)
    .goes_by_address(EXTERNAL)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(|e, c| {
        let World { arr, slot, .. } = setup(e, c);
        if c.word(1) != 0 {
            e.mem.set_u16(arr + 8, 3);
        }
        vec![arr, slot]
    })
    .goes_by_address(&[0x00a7_d330, 0x00a7_d5e0])
    .run()
    .assert_same();
}

#[test]
fn remove_at() {
    Diff::new(entry!(
        0x00c6_2d10,
        array_emitter::remove_at(Ptr<NiTArray>, u32, u32) -> u32
    ))
    .family(&PARTICLES)
    .family(&engine_core::typed::leaf::LEAVES)
    .goes_by_address(EXTERNAL)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(|e, c| {
        let World { arr, out, kind, .. } = setup(e, c);
        vec![arr, out, kind]
    })
    .goes_by_address(&[0x00a7_d330, 0x00a7_d5e0])
    .run()
    .assert_same();
}

#[test]
fn ni_t_array_remove_all() {
    Diff::new(entry!(
        0x00c6_2f40,
        array_emitter::ni_t_array_remove_all(Ptr<NiTArray>)
    ))
    .family(&PARTICLES)
    .family(&engine_core::typed::leaf::LEAVES)
    .goes_by_address(EXTERNAL)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(|e, c| {
        let World { arr, .. } = setup(e, c);
        vec![arr]
    })
    .goes_by_address(&[0x00a7_d330, 0x00a7_d5e0])
    .run()
    .assert_same();
}

#[test]
fn compact() {
    Diff::new(entry!(0x00c6_3030, array_emitter::compact(Ptr<NiTArray>)))
        .family(&PARTICLES)
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(EXTERNAL)
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
        .setup(|e, c| {
            let World { arr, .. } = setup(e, c);
            vec![arr]
        })
        .goes_by_address(&[0x00a7_d330, 0x00a7_d5e0])
        .run()
        .assert_same();
}

#[test]
fn ni_t_primitive_array_scalar_deleting_destructor() {
    Diff::new(entry!(
        0x00c6_3210,
        array_emitter::ni_t_primitive_array_scalar_deleting_destructor(
            Ptr<NiTArray>,
            u32,
        ) -> Ptr<NiTArray>
    ))
    .family(&PARTICLES)
    .family(&engine_core::typed::leaf::LEAVES)
    .goes_by_address(EXTERNAL)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(|e, c| {
        let World { arr, kind, .. } = setup(e, c);
        vec![arr, kind]
    })
    .goes_by_address(&[0x00a7_d330, 0x00a7_d5e0])
    .run()
    .assert_same();
}

#[test]
fn init_array() {
    Diff::new(entry!(
        0x00c6_3260,
        array_emitter::init_array(Ptr<NiTArray>, u16, u16) -> Ptr<NiTArray>
    ))
    .family(&PARTICLES)
    .family(&engine_core::typed::leaf::LEAVES)
    .goes_by_address(EXTERNAL)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(|e, c| {
        let World { arr, kind, .. } = setup(e, c);
        vec![arr, kind, 2]
    })
    .goes_by_address(&[0x00a7_d330, 0x00a7_d5e0])
    .run()
    .assert_same();
}

#[test]
fn delete_extra() {
    Diff::new(entry!(0x00c6_32f0, array_emitter::delete_extra(Ptr, u32) -> Ptr))
        .family(&PARTICLES)
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(EXTERNAL)
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
        .setup(|e, c| {
            let World { em, kind, .. } = setup(e, c);
            vec![em, kind]
        })
        .goes_by_address(&[0x00a7_d330, 0x00a7_d5e0])
        .run()
        .assert_same();
}

#[test]
fn extra_rtti() {
    Diff::new(entry!(0x00c6_32e0, array_emitter::extra_rtti(Ptr) -> u32))
        .family(&PARTICLES)
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(EXTERNAL)
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
        .setup(|e, c| {
            let World { em, .. } = setup(e, c);
            vec![em]
        })
        .goes_by_address(&[0x00a7_d330, 0x00a7_d5e0])
        .run()
        .assert_same();
}

#[test]
fn emitter_rtti() {
    Diff::new(entry!(0x00c6_3320, array_emitter::emitter_rtti(Ptr) -> u32))
        .family(&PARTICLES)
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(EXTERNAL)
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
        .setup(|e, c| {
            let World { em, .. } = setup(e, c);
            vec![em]
        })
        .goes_by_address(&[0x00a7_d330, 0x00a7_d5e0])
        .run()
        .assert_same();
}

#[test]
fn link_object() {
    Diff::new(entry!(0x00c6_1f10, array_emitter::link_object(Ptr, Ptr)))
        .family(&PARTICLES)
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(EXTERNAL)
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
        .setup(|e, c| {
            let World { em, ctx, .. } = setup(e, c);
            vec![em, ctx]
        })
        .goes_by_address(&[0x00a7_d330, 0x00a7_d5e0])
        .run()
        .assert_same();
}

#[test]
fn register_streamables() {
    Diff::new(entry!(0x00c6_1f60, array_emitter::register_streamables(Ptr, Ptr) -> u8))
        .family(&PARTICLES)
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(EXTERNAL)
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
        .setup(|e, c| {
            let World { em, ctx, .. } = setup(e, c);
            vec![em, ctx]
        })
        .goes_by_address(&[0x00a7_d330, 0x00a7_d5e0])
        .run()
        .assert_same();
}

#[test]
fn save_binary() {
    Diff::new(entry!(0x00c6_1f80, array_emitter::save_binary(Ptr, Ptr)))
        .family(&PARTICLES)
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(EXTERNAL)
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
        .setup(|e, c| {
            let World { em, ctx, .. } = setup(e, c);
            vec![em, ctx]
        })
        .goes_by_address(&[0x00a7_d330, 0x00a7_d5e0])
        .run()
        .assert_same();
}

#[test]
fn is_equal() {
    Diff::new(entry!(0x00c6_1fa0, array_emitter::is_equal(Ptr, Ptr) -> u8))
        .family(&PARTICLES)
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(EXTERNAL)
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
        .setup(|e, c| {
            let World { em, ctx, .. } = setup(e, c);
            e.mem.set_u32(ctx + 8, 0);
            vec![em, ctx]
        })
        .goes_by_address(&[0x00a7_d330, 0x00a7_d5e0])
        .run()
        .assert_same();
}

// 1057 / 32767 stored as a float, times 31, is just below one at
// 53 bits. At 24 bits the multiplication rounds to one.
#[test]
fn selection_crosses_an_index_boundary_only_on_main() {
    Diff::new(entry!(
        0x00c6_2390,
        array_emitter::get_a_point(Ptr, u32, u32)
    ))
    .family(&PARTICLES)
    .family(&engine_core::typed::leaf::LEAVES)
    .goes_by_address(EXTERNAL)
    .control_words(&[
        engine_core::typed::MAIN_THREAD,
        engine_core::typed::OTHER_THREADS,
    ])
    .inputs(&[Input::Of(&[2]), Input::Of(&[1])])
    .setup(|e, c| {
        let World {
            em, arr, pos, vel, ..
        } = setup(e, c);
        e.mem.set_u16(arr + 8, 31);
        e.mem.set_u16(arr + 10, 31);
        e.register(0x00ec_adb8, |_, _| 1057u32.into_ret());
        vec![em, pos, vel]
    })
    .goes_by_address(&[0x00a7_d330, 0x00a7_d5e0])
    .run()
    .assert_same();
}

// Leave the rest of the particles family off so the override stays installed
// on every run. Only the deleting destructor is under test here.
#[test]
fn deleting_destructor_bypasses_array_destructor_override() {
    Diff::new(entry!(
        0x00c6_3210,
        array_emitter::ni_t_primitive_array_scalar_deleting_destructor(
            Ptr<NiTArray>,
            u32,
        ) -> Ptr<NiTArray>
    ))
    .goes_by_address(&[0x00aa_10f0, 0x00c6_2890])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        let arr = e.mem.alloc(16);
        let storage = e.mem.alloc(8);
        e.mem.set_u32(arr + 4, storage);
        e.register(0x00c6_2890, |_, _| panic!("00c63210 dispatched 00c62890"));
        e.register_double(0x00aa_10f0, move |e, a| {
            assert_eq!(e.mem.u32(arr), 0x010c_377c);
            assert_eq!(a[0], storage);
            Ret::default()
        });
        e.register_double(0x00aa_4060, move |_, a| {
            assert_eq!(a[1], arr);
            Ret::default()
        });
        vec![arr, c.word(0)]
    })
    .goes_by_address(&[0x00a7_d330, 0x00a7_d5e0])
    .run()
    .assert_same();
}

#[test]
fn object_point_skips_target_scale_zero_and_one() {
    Diff::new(entry!(
        0x00c6_2470,
        array_emitter::object_point(Ptr, u32, u32, u32)
    ))
    .family(&PARTICLES)
    .family(&engine_core::typed::leaf::LEAVES)
    .goes_by_address(EXTERNAL)
    .inputs(&[Input::Of(&[2]), Input::Of(&[1]), Input::Of(&[0, 1])])
    .setup(|e, c| {
        let World {
            em, obj, pos, vel, ..
        } = setup(e, c);
        let scale = if c.word(2) == 0 { 0.0 } else { 1.0 };
        e.mem.set_f32(obj + 0x98, scale);
        e.register(0x0043_9180, |_, _| {
            panic!("object_point scaled position for target scale 0 or 1")
        });
        vec![em, obj, pos, vel]
    })
    .goes_by_address(&[0x00a7_d330, 0x00a7_d5e0])
    .run()
    .assert_same();
}

#[test]
fn set_at_clears_occupied_slot() {
    Diff::new(entry!(
        0x00c6_2b90,
        array_emitter::set_at(Ptr<NiTArray>, u32, u32)
    ))
    .family(&PARTICLES)
    .family(&engine_core::typed::leaf::LEAVES)
    .goes_by_address(EXTERNAL)
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[1])])
    .setup(|e, c| {
        let World {
            arr, kind, slot, ..
        } = setup(e, c);
        e.mem.set_u32(slot, 0);
        vec![arr, kind, slot]
    })
    .goes_by_address(&[0x00a7_d330, 0x00a7_d5e0])
    .run()
    .assert_same();
}

#[test]
fn process_clone_returns_on_emitter_lookup_miss() {
    Diff::new(entry!(0x00c6_1cc0, array_emitter::process_clone(Ptr, u32)))
        .family(&PARTICLES)
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(EXTERNAL)
        .inputs(&[Input::Of(&[0]), Input::Of(&[0])])
        .setup(|e, c| {
            let World { em, ctx, dst, .. } = setup(e, c);
            // `modifier_base::process_clone` writes `clone + 0x10` unconditionally after its
            // first lookup, so return `dst` on that first call and miss on `array_emitter`'s.
            let mut calls = 0u32;
            e.register_double(0x00a5_3c30, move |e, a| {
                let n = calls;
                calls += 1;
                if n == 0 {
                    e.mem.set_u32(a[2], dst);
                    true.into_ret()
                } else {
                    false.into_ret()
                }
            });
            vec![em, ctx]
        })
        .goes_by_address(&[0x00a7_d330, 0x00a7_d5e0])
        .run()
        .assert_same();
}

#[test]
fn create_returns_null_on_allocation_failure() {
    Diff::new(entry!(0x00c6_1e70, array_emitter::create() -> Ptr))
        .family(&PARTICLES)
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(EXTERNAL)
        .inputs(&[Input::Of(&[0]), Input::Of(&[0])])
        .setup(|e, c| {
            setup(e, c);
            e.register(0x00aa_13e0, |_, _| 0u32.into_ret());
            vec![]
        })
        .goes_by_address(&[0x00a7_d330, 0x00a7_d5e0])
        .run()
        .assert_same();
}

#[test]
fn create_clone_with_empty_source() {
    Diff::new(entry!(
        0x00c6_1bc0,
        array_emitter::create_clone(Ptr, u32) -> Ptr
    ))
    .family(&PARTICLES)
    .family(&engine_core::typed::leaf::LEAVES)
    .goes_by_address(EXTERNAL)
    .inputs(&[Input::Of(&[0]), Input::Of(&[0]), Input::Flag])
    // The executable calls CopyMembers even when the allocation returned null.
    .expect_stops(|c| c.word(2) != 0)
    .setup(|e, c| {
        let World { em, ctx, .. } = setup(e, c);
        if c.word(2) != 0 {
            e.register(0x00aa_13e0, |_, _| 0u32.into_ret());
        }
        vec![em, ctx]
    })
    .goes_by_address(&[0x00a7_d330, 0x00a7_d5e0])
    .run()
    .assert_same();
}

#[test]
fn resize_objects_keeps_unchanged_capacity() {
    Diff::new(entry!(
        0x00c6_28c0,
        array_emitter::resize_objects(Ptr<NiTArray>, u32)
    ))
    .family(&PARTICLES)
    .family(&engine_core::typed::leaf::LEAVES)
    .goes_by_address(EXTERNAL)
    .inputs(&[Input::Of(&[0]), Input::Flag])
    .setup(|e, c| {
        let World { arr, .. } = setup(e, c);
        let cap = u32::from(e.mem.u16(arr + 8));
        vec![arr, cap]
    })
    .goes_by_address(&[0x00a7_d330, 0x00a7_d5e0])
    .run()
    .assert_same();
}
