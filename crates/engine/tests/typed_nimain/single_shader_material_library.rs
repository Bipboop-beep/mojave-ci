//! Differential tests for `NiSingleShaderMaterialLibrary` (`gamebryo-033`, 9 functions).

use super::math_world::object_world;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::nimain::{single_shader_material_library, NIMAIN};
use std::cell::Cell;
use std::rc::Rc;

const SHADER_FACTORY_SINGLETON: u32 = 0x011f_6044;
const EMPTY_FIXED_STRING: u32 = 0x0109_b220;
const LIBRARY_SLOT: u32 = 0x011f_5e40;
const LIBRARY_LIST: u32 = 0x011f_5e44;

const GET_FIXED_STRING: u32 = 0x00a5_b690;
const LIST_REALLOC: u32 = 0x00a3_11e0;
const LIBRARY_BASE_DESTRUCT: u32 = 0x00a8_fdb0;
const MATERIAL_FIND: u32 = 0x00a8_fe20;
const MAP_SET_AT: u32 = 0x00a6_e980;
const NI_NEW: u32 = 0x00aa_13e0;
const NI_SIZED_DELETE: u32 = 0x00aa_1460;

const FAKE_FIRST_LIB: u32 = 0x00ff_6380;
const FAKE_NEXT_LIB: u32 = 0x00ff_6384;
const FAKE_LIB_DESC: u32 = 0x00ff_6388;
const FAKE_DESC_NAME: u32 = 0x00ff_638c;
const FAKE_SDTOR: u32 = 0x00ff_6390;

fn setup_lib_world(e: &mut Engine) -> (u32, u32) {
    object_world(e);
    e.map(0x0109_b000, 0x1000);
    e.map(0x011f_5000, 0x2000);
    let empty = e.mem.alloc(16) + 8;
    let named = e.mem.alloc(16) + 8;
    e.mem.set_u32(named - 8, 5);
    e.mem.set_u32(EMPTY_FIXED_STRING, empty);
    e.register_double(GET_FIXED_STRING, move |_, _| named.into_ret());
    e.register(NI_NEW, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
    e.register(NI_SIZED_DELETE, |_, _| Ret::default());
    e.register(LIBRARY_BASE_DESTRUCT, |_, _| Ret::default());
    e.register(MAP_SET_AT, |_, _| Ret::default());
    e.register(FAKE_SDTOR, |_, _| Ret::default());
    e.register(LIST_REALLOC, |e, a| {
        let (list, cap) = (a[0], a[1]);
        let arr = e.mem.alloc(cap.max(1) * 4);
        let old = e.mem.u32(list);
        let count = e.mem.u32(list + 8);
        for i in 0..count {
            let w = e.mem.u32(old + i * 4);
            e.mem.set_u32(arr + i * 4, w);
        }
        e.mem.set_u32(list, arr);
        e.mem.set_u32(list + 4, cap);
        Ret::default()
    });
    (empty, named)
}

fn make_shader_lib(e: &mut Engine, descs: &[u32]) -> u32 {
    let lib_desc = e.mem.alloc(0x48);
    let arr = e.mem.alloc((descs.len().max(1) * 4) as u32);
    for (i, &d) in descs.iter().enumerate() {
        e.mem.set_u32(arr + 4 * i as u32, d);
    }
    e.mem.set_u32(lib_desc + 0x3c, arr);
    e.mem.set_u16(lib_desc + 0x44, descs.len() as u16);
    let lvt = e.mem.alloc(0x20);
    e.mem.set_u32(lvt + 0x14, FAKE_LIB_DESC);
    let lib = e.mem.alloc(0x10);
    e.mem.set_u32(lib, lvt);
    e.mem.set_u32(lib + 8, lib_desc);
    lib
}

fn register_factory_libs(e: &mut Engine, libs: Vec<u32>) -> u32 {
    e.register(FAKE_LIB_DESC, |e, a| e.mem.u32(a[0] + 8).into_ret());
    let libs_rc = Rc::new(libs);
    let cursor = Rc::new(Cell::new(0usize));
    let (l1, c1) = (Rc::clone(&libs_rc), Rc::clone(&cursor));
    e.register_double(FAKE_FIRST_LIB, move |_, _| {
        c1.set(0);
        l1.first().copied().unwrap_or(0).into_ret()
    });
    let (l2, c2) = (Rc::clone(&libs_rc), Rc::clone(&cursor));
    e.register_double(FAKE_NEXT_LIB, move |_, _| {
        let next = c2.get() + 1;
        c2.set(next);
        l2.get(next).copied().unwrap_or(0).into_ret()
    });
    let fvt = e.mem.alloc(0x44);
    e.mem.set_u32(fvt + 0x38, FAKE_FIRST_LIB);
    e.mem.set_u32(fvt + 0x3c, FAKE_NEXT_LIB);
    let factory = e.mem.alloc(0x24);
    e.mem.set_u32(factory, fvt);
    e.mem.set_u32(SHADER_FACTORY_SINGLETON, factory);
    factory
}

#[test]
fn single_shader_material_library_lifecycle_and_get_material() {
    Diff::new(entry!(
        0x00a8_fe70,
        single_shader_material_library::material_library_construct(Ptr, Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let (empty, named) = setup_lib_world(e);
        if c.word(0) == 2 {
            let arr = e.mem.alloc(4);
            e.mem.set_u32(LIBRARY_LIST, arr);
            e.mem.set_u32(LIBRARY_LIST + 4, 1);
            e.mem.set_u32(LIBRARY_LIST + 8, 1);
        }
        let this = e.mem.alloc(0x14);
        let slot = e.mem.alloc(4);
        e.mem
            .set_u32(slot, if c.word(0) == 0 { empty } else { named });
        vec![this, slot]
    })
    .goes_by_address(&[0x00a3_11e0])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_fce0,
        single_shader_material_library::construct(Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .setup(|e, _| {
        setup_lib_world(e);
        vec![e.mem.alloc(0x14)]
    })
    .goes_by_address(&[0x00a3_11e0])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_fd30,
        single_shader_material_library::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[LIBRARY_BASE_DESTRUCT, NI_SIZED_DELETE])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        setup_lib_world(e);
        vec![e.mem.alloc(0x14), c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_fcc0,
        single_shader_material_library::sdm_shutdown()
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_lib_world(e);
        if c.word(0) != 0 {
            let vt = e.mem.alloc(8);
            e.mem.set_u32(vt, FAKE_SDTOR);
            let obj = e.mem.alloc(0x14);
            e.mem.set_u32(obj, vt);
            e.mem.set_u32(LIBRARY_SLOT, obj);
        }
        vec![]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_fd60,
        single_shader_material_library::get_material(Ptr, Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[MATERIAL_FIND, NI_NEW, MAP_SET_AT])
    .setup(|e, _| {
        let (_empty, named) = setup_lib_world(e);
        e.register(MATERIAL_FIND, |_, _| 0x5555_6666u32.into_ret());
        let slot = e.mem.alloc(4);
        e.mem.set_u32(slot, named);
        vec![0, slot]
    })
    .run()
    .assert_same();
}

#[test]
fn single_shader_material_library_enumeration() {
    Diff::new(entry!(
        0x00a8_fac0,
        single_shader_material_library::get_first_material_desc(Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        setup_lib_world(e);
        let libs = if c.word(0) == 0 {
            vec![]
        } else {
            let l0 = make_shader_lib(e, &[]);
            let l1 = make_shader_lib(e, &[0xaaaa_0001, 0xaaaa_0002]);
            vec![l0, l1]
        };
        register_factory_libs(e, libs);
        vec![e.mem.alloc(0x14)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_fb50,
        single_shader_material_library::get_next_material_desc(Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_lib_world(e);
        let l0 = make_shader_lib(e, &[0xaaaa_0001, 0xaaaa_0002]);
        let l1 = make_shader_lib(e, &[0xbbbb_0001]);
        register_factory_libs(e, vec![l0, l1]);
        let this = e.mem.alloc(0x14);
        match c.word(0) {
            0 => {
                e.mem.set_u32(this + 0x0c, l0);
                e.mem.set_u32(this + 0x10, 0);
            }
            1 => {
                e.mem.set_u32(this + 0x0c, l0);
                e.mem.set_u32(this + 0x10, 1);
            }
            _ => {
                e.mem.set_u32(this + 0x0c, l1);
                e.mem.set_u32(this + 0x10, 0);
            }
        }
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_fbf0,
        single_shader_material_library::get_material_name(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Of(&[0, 2, 5])])
    .setup(|e, c| {
        setup_lib_world(e);
        e.register(FAKE_DESC_NAME, |_, a| (a[0] + 0x100).into_ret());
        let dvt = e.mem.alloc(0x10);
        e.mem.set_u32(dvt + 8, FAKE_DESC_NAME);
        let d0 = e.mem.alloc(0x10);
        e.mem.set_u32(d0, dvt);
        let d1 = e.mem.alloc(0x10);
        e.mem.set_u32(d1, dvt);
        let d2 = e.mem.alloc(0x10);
        e.mem.set_u32(d2, dvt);
        let l0 = make_shader_lib(e, &[d0, d1]);
        let l1 = make_shader_lib(e, &[d2]);
        register_factory_libs(e, vec![l0, l1]);
        vec![0, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_fc70,
        single_shader_material_library::get_material_count(Ptr) -> u32
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_lib_world(e);
        if c.word(0) != 0 {
            let l0 = make_shader_lib(e, &[0x1111, 0x2222]);
            let l1 = make_shader_lib(e, &[0x3333]);
            register_factory_libs(e, vec![l0, l1]);
        }
        vec![0]
    })
    .run()
    .assert_same();
}
