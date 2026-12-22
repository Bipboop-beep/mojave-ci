//! Differential tests for `engine_typed::collision::collision_data` (26 functions).

use super::bv_harness::{
    alloc_stream, alloc_transform, alloc_viewer_strings, setup_bv, write_cstr, write_pt, BvDiffExt,
    OOM_FLAG,
};
use super::{object, ret, set_answers, set_logged_answer, set_slot};
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_core::typed::diff::Input;
use engine_typed::collision::bv_common::NiCollisionData;
use engine_typed::collision::collision_data;

fn alloc_collision_data(e: &mut Engine) -> u32 {
    let cd = e.mem.alloc(0x50);
    e.mem.set_u32(cd, 0x010f_18bc);
    cd
}

fn alloc_clone_process(e: &mut Engine) -> u32 {
    let process = e.mem.alloc(0x40);
    let map = super::pointer_map::make_pointer_map(e, &[]);
    e.mem.set_u32(process, map);
    process
}

#[test]
fn collision_data_basic_accessors_and_lifecycle() {
    // 00eacd00: RegisterStreamables
    Diff::new(entry!(
        0x00ea_cd00,
        collision_data::register_streamables(Ptr<NiCollisionData>, Ptr) -> bool
    ))
    .bv()
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        setup_bv(e);
        set_logged_answer(e, 0x23, case.word(0));
        let stream = object(e, 0x10);
        e.register(0x00ff_5120, super::logged::<0x23>);
        set_slot(e, stream, 0x24, 0x00ff_5120);
        vec![alloc_collision_data(e), stream]
    })
    .run()
    .assert_same();

    // 00eacd20: GetRTTI
    Diff::new(entry!(
        0x00ea_cd20,
        collision_data::get_rtti(Ptr<NiCollisionData>) -> u32
    ))
    .bv()
    .setup(|e, _| {
        setup_bv(e);
        vec![alloc_collision_data(e)]
    })
    .run()
    .assert_same();

    // 00eacd30: GetVelocity
    Diff::new(entry!(
        0x00ea_cd30,
        collision_data::get_velocity(Ptr<NiCollisionData>, Ptr) -> Ptr
    ))
    .bv()
    .setup(|e, _| {
        setup_bv(e);
        let cd = alloc_collision_data(e);
        write_pt(e, cd + 0x0c, [1.5, -2.25, 3.75]);
        let out = e.mem.alloc(12);
        vec![cd, out]
    })
    .run()
    .assert_same();

    // 00eacd60: construct
    Diff::new(entry!(
        0x00ea_cd60,
        collision_data::construct(Ptr<NiCollisionData>) -> Ptr<NiCollisionData>
    ))
    .bv()
    .setup(|e, _| {
        setup_bv(e);
        let cd = e.mem.alloc(0x50);
        write_pt(e, 0x011f_426c, [0.25, -0.5, 0.75]);
        vec![cd]
    })
    .run()
    .assert_same();

    // 00ead090: create_object (alloc success + OOM)
    Diff::new(entry!(
        0x00ea_d090,
        collision_data::create_object() -> Ptr<NiCollisionData>
    ))
    .bv()
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        setup_bv(e);
        e.mem.set_u32(OOM_FLAG, case.word(0));
        vec![]
    })
    .run()
    .assert_same();

    // 00eacde0: destruct & 00ead0b0: scalar_deleting_destructor
    Diff::new(entry!(
        0x00ea_cde0,
        collision_data::destruct(Ptr<NiCollisionData>)
    ))
    .bv()
    .inputs(&[Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        setup_bv(e);
        let cd = alloc_collision_data(e);
        let wv = e.mem.alloc(16);
        let wn = e.mem.alloc(16);
        e.mem.set_u32(cd + 0x40, wv);
        e.mem.set_u32(cd + 0x44, wn);
        if case.word(0) != 0 {
            let m = object(e, 0x20);
            e.mem.set_u32(cd + 0x2c, m);
        }
        if case.word(1) != 0 {
            let w = object(e, 0x20);
            e.mem.set_u32(cd + 0x30, w);
        }
        if case.word(2) != 0 {
            let r = object(e, 0x20);
            e.mem.set_u32(cd + 0x34, r);
        }
        vec![cd]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00ea_d0b0,
        collision_data::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1, 3])])
    .setup(|e, case| {
        setup_bv(e);
        let cd = alloc_collision_data(e);
        let m = object(e, 0x20);
        e.mem.set_u32(cd + 0x2c, m);
        vec![cd, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn collision_data_abv_initialize_and_viewer_strings() {
    // 00eace50: SetModelSpaceABV
    Diff::new(entry!(
        0x00ea_ce50,
        collision_data::set_model_space_abv(Ptr<NiCollisionData>, Ptr)
    ))
    .bv()
    .inputs(&[Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        setup_bv(e);
        let cd = alloc_collision_data(e);
        if case.word(0) != 0 {
            let m = object(e, 0x20);
            let w = object(e, 0x20);
            e.mem.set_u32(cd + 0x2c, m);
            e.mem.set_u32(cd + 0x30, w);
        }
        if case.word(1) != 0 {
            let s = e.mem.alloc(0xa0);
            e.mem.set_u32(cd + 0x08, s);
        }
        let vol = if case.word(2) != 0 {
            let v = object(e, 0x20);
            let created = object(e, 0x20);
            set_answers(e, v, created, [0; 4]);
            v
        } else {
            0
        };
        vec![cd, vol]
    })
    .run()
    .assert_same();

    // 00eaceb0: Initialize
    Diff::new(entry!(
        0x00ea_ceb0,
        collision_data::initialize(Ptr<NiCollisionData>, Ptr)
    ))
    .bv()
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        setup_bv(e);
        let cd = object(e, 0x50);
        let init = e.mem.alloc(16);
        let scene = e.mem.alloc(0xa0);
        let stream = alloc_stream(e, 0x0a00_0106, &2u32.to_le_bytes());
        let created_vol = object(e, 0x20);
        let world_vol = object(e, 0x20);
        set_answers(e, created_vol, world_vol, [0; 4]);
        e.register_double(0x00ff_5110, move |_, _| ret(created_vol));
        e.mem.set_u32(0x0126_fa7c + 8, 0x00ff_5110);
        e.mem.set_u32(init, scene);
        e.mem.set_u32(init + 4, 2);
        e.mem.set_u32(init + 8, case.word(0));
        e.mem.set_u32(init + 12, stream);
        vec![cd, init]
    })
    .run()
    .assert_same();

    // 00eacef0 & 00eacfd0: GetViewerString overloads
    Diff::new(entry!(
        0x00ea_cef0,
        collision_data::get_viewer_string_collision(Ptr, u32) -> Ptr
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 99])])
    .setup(|e, case| {
        setup_bv(e);
        let name = e.mem.alloc(16);
        write_cstr(e, name, b"mode");
        vec![name, case.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00ea_cfd0,
        collision_data::get_viewer_string_propagation(Ptr, u32) -> Ptr
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 99])])
    .setup(|e, case| {
        setup_bv(e);
        let name = e.mem.alloc(16);
        write_cstr(e, name, b"prop");
        vec![name, case.word(0)]
    })
    .run()
    .assert_same();

    // 00ead870 & 00ead8d0: GetViewerStrings & AddViewerStrings
    Diff::new(entry!(
        0x00ea_d870,
        collision_data::get_viewer_strings(Ptr<NiCollisionData>, Ptr)
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 2])])
    .setup(|e, case| {
        setup_bv(e);
        let cd = object(e, 0x50);
        super::set_slot(e, cd, 0x64, 0x00ff_5020);
        let arr = alloc_viewer_strings(e, case.word(0) as u16, case.word(0) as u16, 4);
        vec![cd, arr]
    })
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00ea_d8d0,
        collision_data::add_viewer_strings(Ptr<NiCollisionData>, Ptr)
    ))
    .bv()
    .inputs(&[Input::Flag, Input::Of(&[0, 4])])
    .setup(|e, case| {
        setup_bv(e);
        let cd = alloc_collision_data(e);
        e.mem.set_u32(cd + 0x24, 1);
        e.mem.set_u32(cd + 0x28, 2);
        write_pt(e, cd + 0x0c, [1.0, 2.0, 3.0]);
        write_pt(e, cd + 0x18, [4.0, 5.0, 6.0]);
        if case.word(0) != 0 {
            let v = object(e, 0x20);
            e.mem.set_u32(cd + 0x2c, v);
        }
        let arr = alloc_viewer_strings(e, case.word(1) as u16, case.word(1) as u16, 4);
        vec![cd, arr]
    })
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
}

#[test]
fn collision_data_ancestor_and_update_world_data() {
    // 00ead0d0: find_ancestor_with_collision
    Diff::new(entry!(
        0x00ea_d0d0,
        collision_data::find_ancestor_with_collision(Ptr<NiCollisionData>, Ptr) -> Ptr
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        setup_bv(e);
        let cd = alloc_collision_data(e);
        let node = match case.word(0) {
            0 => 0,
            1 => e.mem.alloc(0x20),
            2 => {
                let p = e.mem.alloc(0x20);
                e.mem.set_u32(p + 0x1c, 0x1234);
                let c = e.mem.alloc(0x20);
                e.mem.set_u32(c + 0x18, p);
                c
            }
            _ => {
                let gp = e.mem.alloc(0x20);
                e.mem.set_u32(gp + 0x1c, 0x5678);
                let p = e.mem.alloc(0x20);
                e.mem.set_u32(p + 0x18, gp);
                let c = e.mem.alloc(0x20);
                e.mem.set_u32(c + 0x18, p);
                c
            }
        };
        vec![cd, node]
    })
    .run()
    .assert_same();

    // 00ead0f0: UpdateWorldData (all branches + ROUNDING_BY_THREAD for velocity sum)
    Diff::new(entry!(
        0x00ea_d0f0,
        collision_data::update_world_data(Ptr<NiCollisionData>, u32)
    ))
    .bv()
    .inputs(&[Input::Flag, Input::Flag, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        setup_bv(e);
        let cd = alloc_collision_data(e);
        let scene = e.mem.alloc(0xa0);
        e.mem.set_u32(cd + 0x08, scene);
        write_pt(e, cd + 0x0c, [1.0 / 3.0, 1e-4, 7.3]);
        if case.word(0) != 0 {
            let m = object(e, 0x20);
            let w = object(e, 0x20);
            e.mem.set_u32(cd + 0x2c, m);
            e.mem.set_u32(cd + 0x30, w);
        }
        e.mem.set_u8(0x0126_fab0, case.word(1) as u8);
        match case.word(2) {
            0 => {}
            1 => {
                let parent = e.mem.alloc(0xa0);
                let tf = alloc_transform(
                    e,
                    [0.0, -1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0],
                    [0.0, 0.0, 0.0],
                    1.0,
                );
                for i in 0..13u32 {
                    let w = e.mem.u32(tf + 4 * i);
                    e.mem.set_u32(parent + 0x68 + 4 * i, w);
                }
                e.mem.set_u32(scene + 0x18, parent);
            }
            2 => {
                let parent = e.mem.alloc(0xa0);
                let anc_cd = alloc_collision_data(e);
                write_pt(e, anc_cd + 0x18, [1e7, 0.3, -1e-5]);
                e.mem.set_u32(parent + 0x1c, anc_cd);
                let tf = alloc_transform(
                    e,
                    [0.6, 0.8, 0.0, -0.8, 0.6, 0.0, 0.0, 0.0, 1.0],
                    [0.0, 0.0, 0.0],
                    1.0,
                );
                for i in 0..13u32 {
                    let w = e.mem.u32(tf + 4 * i);
                    e.mem.set_u32(parent + 0x68 + 4 * i, w);
                }
                e.mem.set_u32(scene + 0x18, parent);
            }
            _ => {
                let gp = e.mem.alloc(0xa0);
                let anc_cd = alloc_collision_data(e);
                write_pt(e, anc_cd + 0x18, [0.1, 0.2, 0.3]);
                e.mem.set_u32(gp + 0x1c, anc_cd);
                let parent = e.mem.alloc(0xa0);
                e.mem.set_u32(parent + 0x18, gp);
                let tf = alloc_transform(
                    e,
                    [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
                    [0.0, 0.0, 0.0],
                    1.0,
                );
                for i in 0..13u32 {
                    let w = e.mem.u32(tf + 4 * i);
                    e.mem.set_u32(parent + 0x68 + 4 * i, w);
                }
                e.mem.set_u32(scene + 0x18, parent);
            }
        }
        vec![cd, 0]
    })
    .rounding_by_thread()
    .run()
    .assert_same();
}

#[test]
fn collision_data_vertices_obb_and_equality() {
    // 00ead1e0: create_world_vertices
    Diff::new(entry!(
        0x00ea_d1e0,
        collision_data::create_world_vertices(Ptr<NiCollisionData>)
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, case| {
        setup_bv(e);
        let cd = alloc_collision_data(e);
        let mode = case.word(0);
        if mode > 0 {
            let scene = object(e, 0xd0);
            e.mem.set_u32(cd + 0x08, scene);
            if mode >= 2 {
                set_answers(e, scene, scene, [0; 4]);
                let data = e.mem.alloc(0x50);
                e.mem.set_u32(scene + 0xb8, data);
                if mode == 3 {
                    let wv = e.mem.alloc(16);
                    e.mem.set_u32(cd + 0x40, wv);
                }
                if mode == 5 {
                    e.mem.set_u16(data + 8, 6);
                    e.mem.set_u16(data + 0x40, 2);
                }
            }
        }
        vec![cd]
    })
    .run()
    .assert_same();

    // 00ead250: update_world_vertices
    Diff::new(entry!(
        0x00ea_d250,
        collision_data::update_world_vertices(Ptr<NiCollisionData>)
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, case| {
        setup_bv(e);
        let cd = alloc_collision_data(e);
        let mode = case.word(0);
        if mode >= 1 {
            let scene = object(e, 0xd0);
            e.mem.set_u32(cd + 0x08, scene);
            if mode >= 2 {
                set_answers(e, scene, scene, [0; 4]);
                let data = object(e, 0x50);
                set_answers(e, data, 4, [0; 4]);
                let verts = e.mem.alloc(48);
                e.mem.set_u32(data + 0x20, verts);
                e.mem.set_u32(scene + 0xb8, data);
                if mode >= 3 {
                    let wv = e.mem.alloc(48);
                    e.mem.set_u32(cd + 0x40, wv);
                }
                if mode >= 4 {
                    e.mem.set_u8(cd + 0x48, 1);
                }
            }
        }
        vec![cd]
    })
    .run()
    .assert_same();

    // 00ead2b0: IsEqual
    Diff::new(entry!(
        0x00ea_d2b0,
        collision_data::is_equal(Ptr<NiCollisionData>, Ptr<NiCollisionData>) -> bool
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8])])
    .setup(|e, case| {
        setup_bv(e);
        let this = alloc_collision_data(e);
        let other = object(e, 0x50);
        let mode = case.word(0);
        set_logged_answer(e, 0x26, u32::from(mode != 0));
        let rtti_chain = e.mem.alloc(8);
        e.mem.set_u32(rtti_chain + 4, 0x0126_fab4);
        let bad_rtti = e.mem.alloc(8);
        let rtti = 0x0126_fab4;
        let name = e.mem.alloc(0x18);
        e.mem.set_cstr(name, b"NiCollisionData");
        e.mem.set_u32(rtti, name);
        e.mem
            .set_u32(rtti_chain, if mode == 0 { name + 2 } else { name });
        e.mem.set_u32(bad_rtti, name);
        e.mem.set_u32(0x010f_18bc + 8, 0x00ff_5124);
        e.register_double(0x00ff_5124, move |_, _| ret(rtti));
        set_answers(
            e,
            other,
            if mode == 2 { bad_rtti } else { rtti_chain },
            [0; 4],
        );
        e.mem.set_u32(this + 0x28, 2);
        e.mem.set_u32(other + 0x28, if mode == 3 { 1 } else { 2 });
        e.mem.set_u32(this + 0x24, 1);
        e.mem.set_u32(other + 0x24, if mode == 4 { 3 } else { 1 });
        match mode {
            1 => return vec![this, 0],
            5 => {
                let va = object(e, 0x10);
                let vb = object(e, 0x10);
                set_answers(e, va, 2, [0; 4]);
                set_answers(e, vb, 2, [0; 4]);
                e.mem.set_u32(this + 0x2c, va);
                e.mem.set_u32(other + 0x2c, vb);
            }
            6 => {
                let va = object(e, 0x10);
                let vb = object(e, 0x10);
                set_answers(e, va, 2, [0; 4]);
                set_answers(e, vb, 3, [0; 4]);
                e.mem.set_u32(this + 0x2c, va);
                e.mem.set_u32(other + 0x2c, vb);
            }
            7 => {
                let v = object(e, 0x10);
                e.mem.set_u32(other + 0x2c, v);
            }
            _ => {}
        }
        vec![this, other]
    })
    .run()
    .assert_same();

    // 00ead330: SetSceneGraphObject
    Diff::new(entry!(
        0x00ea_d330,
        collision_data::set_scene_graph_object(Ptr<NiCollisionData>, Ptr)
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        setup_bv(e);
        let cd = alloc_collision_data(e);
        e.mem.set_u32(cd + 0x28, case.word(0));
        let scene = match case.word(1) {
            0 => 0,
            1 => object(e, 0xd0),
            2 => {
                let s = object(e, 0xd0);
                set_answers(e, s, s, [0; 4]);
                s
            }
            _ => {
                let s = object(e, 0xd0);
                set_answers(e, s, s, [0; 4]);
                let data = e.mem.alloc(0x50);
                e.mem.set_u8(data + 0x38, 0x04);
                e.mem.set_u32(s + 0xb8, data);
                s
            }
        };
        e.mem.set_u32(cd + 0x08, scene);
        vec![cd, scene]
    })
    .goes_by_address(&[0x0062_bc90])
    .run()
    .assert_same();

    // 00ead380: create_obb (both RTTI paths, degenerate triangle filtering, OOM, existing root)
    Diff::new(entry!(
        0x00ea_d380,
        collision_data::create_obb(Ptr<NiCollisionData>, u32)
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5]), Input::Flag])
    .setup(|e, case| {
        setup_bv(e);
        // Stand in NiOBBRoot ctor (00eb5f10) in commit 1? Actually 00eb5f10 is translated in
        // engine-gamebryo, so stand it in or let real run? Let's register a logger at 00eb5f10
        // ONLY if needed; wait: real 00eb5f10 is translated so let's pass real vertices & tris!
        let cd = alloc_collision_data(e);
        let mode = case.word(0);
        let oom = case.word(1);
        if mode == 0 {
            return vec![cd, 1];
        }
        let scene = object(e, 0xd0);
        e.mem.set_u32(cd + 0x08, scene);
        let rtti = match mode {
            1 | 2 => 0x011f_4a40,
            3 | 4 => 0x011f_4a20,
            _ => e.mem.alloc(8),
        };
        set_slot(e, scene, 0, 0x00ff_5120);
        e.register_double(0x00ff_5120, move |_, _| ret(rtti));
        set_answers(e, scene, scene, [0; 4]);
        if mode == 2 || mode == 4 {
            e.mem.set_u32(cd + 0x34, 0xdead_beef);
            return vec![cd, 1];
        }
        let data = object(e, 0x60);
        e.mem.set_u32(scene + 0xb8, data);
        let verts = e.mem.alloc(36);
        write_pt(e, verts, [0.0, 0.0, 0.0]);
        write_pt(e, verts + 12, [1.0, 0.0, 0.0]);
        write_pt(e, verts + 24, [0.0, 1.0, 0.0]);
        e.mem.set_u32(data + 0x20, verts);
        e.mem.set_u16(data + 8, 3);
        let tris = e.mem.alloc(12);
        e.mem.set_u16(tris, 0);
        e.mem.set_u16(tris + 2, 1);
        e.mem.set_u16(tris + 4, 2);
        e.mem.set_u32(data + 0x44, tris);
        e.mem.set_u16(data + 0x40, if mode == 3 { 2 } else { 1 });
        // Slot +0xac of data: tri 0 -> (0,1,2), tri 1 -> degenerate (1,1,2)
        set_slot(e, data, 0xac, 0x00ff_5124);
        e.register(0x00ff_5124, |e, a| {
            let idx = a[1];
            if idx == 0 {
                e.mem.set_u16(a[2], 0);
                e.mem.set_u16(a[3], 1);
                e.mem.set_u16(a[4], 2);
            } else {
                e.mem.set_u16(a[2], 1);
                e.mem.set_u16(a[3], 1);
                e.mem.set_u16(a[4], 2);
            }
            ret(0)
        });
        let wv = e.mem.alloc(36);
        for i in 0..9u32 {
            let w = e.mem.u32(verts + 4 * i);
            e.mem.set_u32(wv + 4 * i, w);
        }
        e.mem.set_u32(cd + 0x40, wv);
        if oom != 0 {
            e.mem.set_u32(OOM_FLAG, 1);
        }
        vec![cd, 1]
    })
    .run()
    .assert_same();
}

#[test]
fn collision_data_convert_copy_stream_and_clone() {
    // 00ead550: Convert
    Diff::new(entry!(
        0x00ea_d550,
        collision_data::convert_version(Ptr<NiCollisionData>, u32, u32)
    ))
    .bv()
    .inputs(&[
        Input::Of(&[0x0a00_0105, 0x0a00_0106]),
        Input::Of(&[0, 1, 2, 3, 4, 5]),
        Input::Flag,
    ])
    .setup(|e, case| {
        setup_bv(e);
        let cd = alloc_collision_data(e);
        let s = object(e, 0xd0);
        set_answers(e, s, s, [0; 4]);
        let data = e.mem.alloc(0x50);
        e.mem.set_u32(s + 0xb8, data);
        e.mem.set_u32(cd + 0x08, s);
        e.mem.set_u32(cd + 0x24, case.word(1));
        if case.word(2) != 0 {
            let v = object(e, 0x20);
            e.mem.set_u32(cd + 0x2c, v);
        }
        vec![cd, case.word(0), 0]
    })
    .run()
    .assert_same();

    // 00ead610: copy_members & 00eada20: create_clone
    Diff::new(entry!(
        0x00ea_d610,
        collision_data::copy_members(Ptr<NiCollisionData>, Ptr<NiCollisionData>, u32)
    ))
    .bv()
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        setup_bv(e);
        let src = alloc_collision_data(e);
        let dst = alloc_collision_data(e);
        e.mem.set_u32(src + 0x24, 1);
        e.mem.set_u32(src + 0x28, 2);
        if case.word(0) != 0 {
            let model = object(e, 0x20);
            let cloned = object(e, 0x20);
            let world = object(e, 0x20);
            set_answers(e, model, cloned, [0; 4]);
            set_answers(e, cloned, world, [0; 4]);
            e.mem.set_u32(src + 0x2c, model);
        }
        if case.word(1) != 0 {
            e.mem.set_u32(src + 0x34, 0x1111);
        }
        vec![src, dst, alloc_clone_process(e)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00ea_da20,
        collision_data::create_clone(Ptr<NiCollisionData>, u32) -> Ptr<NiCollisionData>
    ))
    .bv()
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        setup_bv(e);
        let src = alloc_collision_data(e);
        e.mem.set_u32(src + 0x24, 2);
        e.mem.set_u32(src + 0x28, 1);
        if case.word(0) != 0 {
            e.mem.set_u32(OOM_FLAG, 1);
            // When OOM, copy_members receives null dest; skip dereferencing dest by keeping src
            // simple — wait, copy_members writes dest+0x24 so only test OOM if page 0 is mapped.
            e.map(0, 0x1000);
        }
        vec![src, alloc_clone_process(e)]
    })
    .run()
    .assert_same();

    // 00ead670: LoadBinary
    Diff::new(entry!(
        0x00ea_d670,
        collision_data::load_binary(Ptr<NiCollisionData>, Ptr)
    ))
    .bv()
    .inputs(&[Input::Of(&[0x0a00_0105, 0x0a00_0106]), Input::Flag])
    .setup(|e, case| {
        setup_bv(e);
        let cd = alloc_collision_data(e);
        let ver = case.word(0);
        let has_abv = case.word(1) as u8;
        let mut bytes = Vec::new();
        e.mem.set_u32(0x010f_18bc + 0x84, 0x00ff_5128);
        e.register(0x00ff_5128, |_, _| Ret::default());
        bytes.extend_from_slice(&0u32.to_le_bytes()); // Group ID
        bytes.extend_from_slice(&0u32.to_le_bytes()); // Scene object link
        bytes.extend_from_slice(&2u32.to_le_bytes());
        if ver >= 0x0a00_0106 {
            bytes.extend_from_slice(&1u32.to_le_bytes());
        }
        bytes.push(has_abv);
        bytes.extend_from_slice(&2u32.to_le_bytes());
        let stream = alloc_stream(e, ver, &bytes);
        let groups = e.mem.alloc(4);
        e.mem.set_u32(stream + 0xcc, groups);
        let vol = object(e, 0x20);
        let world = object(e, 0x20);
        set_answers(e, vol, world, [0; 4]);
        e.register_double(0x00ff_5130, move |_, _| ret(vol));
        e.mem.set_u32(0x0126_fa7c + 8, 0x00ff_5130);
        vec![cd, stream]
    })
    .run()
    .assert_same();

    // 00ead760: LinkObject
    Diff::new(entry!(
        0x00ea_d760,
        collision_data::link_object(Ptr<NiCollisionData>, Ptr)
    ))
    .bv()
    .inputs(&[Input::Of(&[0x0a00_010f, 0x0a00_0110])])
    .setup(|e, case| {
        setup_bv(e);
        let cd = alloc_collision_data(e);
        let s = object(e, 0xd0);
        set_answers(e, s, s, [0; 4]);
        let data = e.mem.alloc(0x50);
        e.mem.set_u32(s + 0xb8, data);
        e.mem.set_u32(cd + 0x08, s);
        e.mem.set_u32(cd + 0x28, 1);
        let stream = alloc_stream(e, case.word(0), &[]);
        let objects = e.mem.alloc(4);
        e.mem.set_u32(objects, s);
        e.mem.set_u32(stream + 0x1f0, objects);
        e.mem.set_u32(stream + 0x1f4, 1);
        e.mem.set_u32(stream + 0x1f8, 1);
        e.mem.set_u32(stream + 0x25c, 1);
        vec![cd, stream]
    })
    .run()
    .assert_same();

    // 00ead7b0: SaveBinary
    Diff::new(entry!(
        0x00ea_d7b0,
        collision_data::save_binary(Ptr<NiCollisionData>, Ptr)
    ))
    .bv()
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        setup_bv(e);
        let cd = alloc_collision_data(e);
        e.mem.set_u32(cd + 0x24, 2);
        e.mem.set_u32(cd + 0x28, 1);
        if case.word(0) != 0 {
            let obj = object(e, 0x40);
            e.mem.set_u32(cd + 0x2c, obj);
        }
        let stream = alloc_stream(e, 0x0a00_0106, &[]);
        vec![cd, stream]
    })
    .run()
    .assert_same();
}
