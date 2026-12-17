//! Differential tests for `NiMaterial` (`00a8f860`..`00a8fa10`).

use super::math_world::sync_doubles;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{material, NIMAIN};

const MATERIAL_MAP: u32 = 0x011f_5e34;
const EMPTY_FIXED_STRING: u32 = 0x0109_b220;
const REF_OBJECT_COUNT: u32 = 0x011f_4400;
const MAP_GET_NEXT: u32 = 0x00a8_f770;
const MAP_REMOVE_ALL: u32 = 0x00aa_01f0;
const MAP_SET_AT: u32 = 0x00a6_e980;
const MAP_REMOVE_KEY: u32 = 0x00aa_0250;
const FREE_BLOCK: u32 = 0x00aa_10f0;
const DEALLOCATE: u32 = 0x00aa_4060;
const SIZED_DELETE: u32 = 0x00aa_1460;
const FAKE_NOTIFY: u32 = 0x00ff_2950;

#[test]
fn material_rtti_and_unload_all() {
    Diff::new(entry!(0x00a8_f860, material::get_rtti() -> Ptr))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .inputs(&[])
        .setup(|_, _| vec![])
        .run()
        .assert_same();

    Diff::new(entry!(0x00a8_f870, material::unload_all_materials()))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            sync_doubles(e);
            e.map(0x011f_5000, 0x1000);
            e.map(0x0109_b000, 0x1000);
            let empty_str = e.mem.alloc(0x10) + 8;
            let live_str = e.mem.alloc(0x10) + 8;
            e.mem.set_u32(live_str - 8, 5);
            e.mem.set_u32(EMPTY_FIXED_STRING, empty_str);

            let map = e.mem.alloc(0x10);
            let buckets = e.mem.alloc(0x10);
            e.mem.set_u32(MATERIAL_MAP, map);
            e.mem.set_u32(map + 4, if c.word(0) == 0 { 0 } else { 3 });
            e.mem.set_u32(map + 8, buckets);

            let vt = e.mem.alloc(0x60);
            e.mem.set_u32(vt + 0x50, FAKE_NOTIFY);
            e.register(FAKE_NOTIFY, |_, _| Ret::default());
            let mat1 = e.mem.alloc(8);
            let mat2 = e.mem.alloc(8);
            e.mem.set_u32(mat1, vt);
            e.mem.set_u32(mat2, vt);
            if c.word(0) == 2 {
                e.mem.set_u32(buckets + 4, 0x1001);
            }
            let step = std::rc::Rc::new(std::cell::Cell::new(0u32));
            let s = step.clone();
            e.register_double(MAP_GET_NEXT, move |e, a| {
                let n = s.get();
                s.set(n + 1);
                match n {
                    0 => {
                        e.mem.set_u32(a[1], 0x1002);
                        e.mem.set_u32(a[2], empty_str);
                        e.mem.set_u32(a[3], mat1);
                    }
                    1 => {
                        e.mem.set_u32(a[1], 0x1003);
                        e.mem.set_u32(a[2], live_str);
                        e.mem.set_u32(a[3], 0);
                    }
                    _ => {
                        e.mem.set_u32(a[1], 0);
                        e.mem.set_u32(a[2], live_str);
                        e.mem.set_u32(a[3], mat2);
                    }
                }
                Ret::default()
            });
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn material_construct_and_destructors() {
    Diff::new(entry!(
        0x00a8_f910,
        material::map_base_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[MAP_REMOVE_ALL, FREE_BLOCK])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        e.register(MAP_REMOVE_ALL, |_, _| Ret::default());
        e.register(FREE_BLOCK, |_, _| Ret::default());
        e.register(DEALLOCATE, |_, _| Ret::default());
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(this + 8, 0x3333_0000);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_fa10,
        material::map_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[MAP_REMOVE_ALL, FREE_BLOCK])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        e.register(MAP_REMOVE_ALL, |_, _| Ret::default());
        e.register(FREE_BLOCK, |_, _| Ret::default());
        e.register(DEALLOCATE, |_, _| Ret::default());
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(this + 8, 0x3333_0000);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a8_f950, material::construct(Ptr, Ptr) -> Ptr))
        .family(&NIMAIN)
        .goes_by_address(&[MAP_SET_AT])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            sync_doubles(e);
            e.map(0x011f_4000, 0x1000);
            e.map(0x011f_5000, 0x1000);
            e.map(0x0109_b000, 0x1000);
            e.mem.set_u32(REF_OBJECT_COUNT, 4);
            e.mem.set_u32(MATERIAL_MAP, 0x4444_0000);
            let empty_str = e.mem.alloc(0x10) + 8;
            let live_str = e.mem.alloc(0x10) + 8;
            e.mem.set_u32(live_str - 8, 2);
            e.mem.set_u32(EMPTY_FIXED_STRING, empty_str);
            e.register(MAP_SET_AT, |_, _| Ret::default());
            let this = e.mem.alloc(0x10);
            let name = e.mem.alloc(4);
            e.mem
                .set_u32(name, if c.word(0) == 0 { empty_str } else { live_str });
            vec![this, name]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a8_f9b0,
        material::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[SIZED_DELETE])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1])])
    .setup(|e, c| {
        sync_doubles(e);
        e.map(0x011f_4000, 0x1000);
        e.map(0x011f_5000, 0x1000);
        e.map(0x0109_b000, 0x1000);
        e.mem.set_u32(REF_OBJECT_COUNT, 4);
        e.mem.set_u32(MATERIAL_MAP, 0x4444_0000);
        let empty_str = e.mem.alloc(0x10) + 8;
        let live_str = e.mem.alloc(0x10) + 8;
        e.mem.set_u32(live_str - 8, 3);
        e.mem.set_u32(EMPTY_FIXED_STRING, empty_str);
        e.register(MAP_REMOVE_KEY, |_, _| Ret::default());
        e.register(SIZED_DELETE, |_, _| Ret::default());
        let this = e.mem.alloc(0x10);
        e.mem
            .set_u32(this + 8, if c.word(0) == 0 { empty_str } else { live_str });
        vec![this, c.word(1)]
    })
    .run()
    .assert_same();
}
