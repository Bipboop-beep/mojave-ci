//! Differential tests for `NiShaderFactory` and `NiGlobalConstantEntry` (`gamebryo-033`,
//! 11 functions).

use super::math_world::object_world;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::nimain::{shader_factory, NIMAIN};

const SHADER_FACTORY_SINGLETON: u32 = 0x011f_6044;
const EMPTY_FIXED_STRING: u32 = 0x0109_b220;

const NI_NEW: u32 = 0x00aa_13e0;
const NI_SIZED_DELETE: u32 = 0x00aa_1460;
const NI_FREE: u32 = 0x00aa_10f0;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_MANAGER_DEALLOCATE: u32 = 0x00aa_4060;
const FIXED_STRING_FROM: u32 = 0x00a5_b690;
const ENTRY_SET_DATA: u32 = 0x00aa_1010;
const MAP_SET_AT: u32 = 0x00a6_e980;
const MAP_REMOVE_ALL: u32 = 0x00aa_01f0;
const MAP_REMOVE_KEY: u32 = 0x00aa_0250;
const VSPRINTF_S: u32 = 0x00ec_6bb5;

const FAKE_UNREG_SHADERS: u32 = 0x00ff_6300;
const FAKE_UNREG_LIBS: u32 = 0x00ff_6304;
const FAKE_ERROR_CB: u32 = 0x00ff_6308;
const FAKE_DELETE_THIS: u32 = 0x00ff_630c;

fn init_factory_world(e: &mut Engine) -> (u32, u32) {
    object_world(e);
    e.map(0x0109_b000, 0x1000);
    e.map(0x011f_6000, 0x1000);
    let empty = e.mem.alloc(16) + 8;
    let named = e.mem.alloc(16) + 8;
    e.mem.set_u32(named - 8, 5);
    e.mem.set_u32(EMPTY_FIXED_STRING, empty);
    e.register(NI_NEW, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
    e.register(NI_SIZED_DELETE, |_, _| Ret::default());
    e.register(NI_FREE, |_, _| Ret::default());
    e.register(MEMORY_MANAGER_ALLOCATE, |e, a| {
        e.mem.alloc(a[1].max(1)).into_ret()
    });
    e.register(MEMORY_MANAGER_DEALLOCATE, |_, _| Ret::default());
    e.register_double(FIXED_STRING_FROM, move |_, _| named.into_ret());
    e.register(ENTRY_SET_DATA, |_, _| Ret::default());
    e.register(MAP_SET_AT, |_, _| Ret::default());
    e.register(MAP_REMOVE_ALL, |_, _| Ret::default());
    e.register(MAP_REMOVE_KEY, |_, _| Ret::default());
    e.register(VSPRINTF_S, |_, _| 5u32.into_ret());
    e.register(FAKE_UNREG_SHADERS, |_, _| Ret::default());
    e.register(FAKE_UNREG_LIBS, |_, _| Ret::default());
    e.register(FAKE_ERROR_CB, |_, a| (a[1] + a[2]).into_ret());
    e.register(FAKE_DELETE_THIS, |_, _| Ret::default());
    (empty, named)
}

#[test]
fn shader_factory_singleton_error_and_stub() {
    Diff::new(entry!(0x00a9_fff0, shader_factory::get_instance() -> u32))
        .family(&NIMAIN)
        .inputs(&[Input::Of(&[0, 0x4444_5555])])
        .setup(|e, c| {
            e.map(0x011f_6000, 0x1000);
            e.mem.set_u32(SHADER_FACTORY_SINGLETON, c.word(0));
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00aa_0000,
        shader_factory::unregister_all_shaders()
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        init_factory_world(e);
        if c.word(0) != 0 {
            let vt = e.mem.alloc(0x40);
            e.mem.set_u32(vt + 0x20, FAKE_UNREG_SHADERS);
            let f = e.mem.alloc(0x24);
            e.mem.set_u32(f, vt);
            e.mem.set_u32(SHADER_FACTORY_SINGLETON, f);
        }
        vec![]
    })
    .run()
    .assert_same();

    Diff::new((0x00aa_0020, shader_factory::report_error_entry as AbiFn))
        .family(&NIMAIN)
        .goes_by_address(&[VSPRINTF_S])
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            init_factory_world(e);
            if c.word(0) >= 1 {
                let f = e.mem.alloc(0x24);
                if c.word(0) == 2 {
                    e.mem.set_u32(f + 0x20, FAKE_ERROR_CB);
                }
                e.mem.set_u32(SHADER_FACTORY_SINGLETON, f);
            }
            let fmt = e.mem.alloc(16);
            e.mem.write(fmt, b"%d %d\0");
            vec![7, 11, fmt, 100, 200]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00aa_00c0,
        shader_factory::stub_false(Ptr, u32, u32) -> bool
    ))
    .family(&NIMAIN)
    .setup(|_, _| vec![0, 1, 2])
    .run()
    .assert_same();
}

#[test]
fn global_constant_entry_and_map_lifecycle() {
    Diff::new(entry!(
        0x00aa_00d0,
        shader_factory::global_constant_entry_construct(Ptr, Ptr, u32, u32, Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[ENTRY_SET_DATA])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        init_factory_world(e);
        let this = e.mem.alloc(0x18);
        let text = e.mem.alloc(16);
        e.mem.write(text, b"ConstA\0");
        let name = if c.word(0) != 0 { text } else { 0 };
        vec![this, name, 3, 16, 0x9000]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00aa_0190,
        shader_factory::global_constant_entry_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_FREE, NI_SIZED_DELETE])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        let (empty, named) = init_factory_world(e);
        let this = e.mem.alloc(0x18);
        e.mem
            .set_u32(this + 8, if c.word(0) & 2 != 0 { named } else { empty });
        e.mem.set_u32(this + 0x14, 0x8888);
        vec![this, c.word(0) & 1]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00aa_02f0,
        shader_factory::constant_map_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[MAP_REMOVE_ALL, NI_FREE])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        init_factory_world(e);
        let map = e.mem.alloc(0x10);
        e.mem.set_u32(map + 8, 0x7777);
        vec![map, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn register_release_and_destruct_shader_factory() {
    Diff::new(entry!(
        0x00aa_0400,
        shader_factory::register_global_shader_constant(Ptr, u32, u32, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_NEW, ENTRY_SET_DATA, MAP_SET_AT])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let (_empty, named) = init_factory_world(e);
        let name_slot = e.mem.alloc(4);
        e.mem.set_u32(name_slot, named);
        if c.word(0) != 0 {
            let f = e.mem.alloc(0x24);
            let buckets = e.mem.alloc(16);
            e.mem.set_u32(f + 0x0c, 4);
            e.mem.set_u32(f + 0x10, buckets);
            e.mem.set_u32(SHADER_FACTORY_SINGLETON, f);
            match c.word(0) {
                1 | 2 => {
                    let entry = e.mem.alloc(0x18);
                    e.mem.set_u32(entry + 4, 1);
                    e.mem
                        .set_u32(entry + 0x0c, if c.word(0) == 1 { 5 } else { 9 });
                    let item = e.mem.alloc(12);
                    e.mem.set_u32(item + 4, named);
                    e.mem.set_u32(item + 8, entry);
                    e.mem.set_u32(buckets + (named % 4) * 4, item);
                }
                3 => {
                    e.register(NI_NEW, |_, _| 0u32.into_ret());
                }
                _ => {}
            }
        }
        vec![name_slot, 5, 16, 0x9000]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00aa_04e0,
        shader_factory::release_global_shader_constant(Ptr) -> bool
    ))
    .goes_by_address(&[MAP_REMOVE_KEY])
    .family(&NIMAIN)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let (_empty, named) = init_factory_world(e);
        let name_slot = e.mem.alloc(4);
        e.mem.set_u32(name_slot, named);
        if c.word(0) != 0 {
            let f = e.mem.alloc(0x24);
            let buckets = e.mem.alloc(16);
            e.mem.set_u32(f + 0x0c, 4);
            e.mem.set_u32(f + 0x10, buckets);
            e.mem.set_u32(SHADER_FACTORY_SINGLETON, f);
            if c.word(0) >= 2 {
                let item = e.mem.alloc(12);
                e.mem.set_u32(item + 4, named);
                if c.word(0) >= 3 {
                    let evt = e.mem.alloc(8);
                    e.mem.set_u32(evt + 4, FAKE_DELETE_THIS);
                    let entry = e.mem.alloc(0x18);
                    e.mem.set_u32(entry, evt);
                    e.mem.set_u32(entry + 4, if c.word(0) == 3 { 2 } else { 1 });
                    e.mem.set_u32(item + 8, entry);
                }
                e.mem.set_u32(buckets + (named % 4) * 4, item);
            }
        }
        vec![name_slot]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00aa_05a0, shader_factory::destruct(Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[MAP_REMOVE_ALL, NI_FREE])
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            let (_empty, named) = init_factory_world(e);
            let vt = e.mem.alloc(0x40);
            e.mem.set_u32(vt + 0x20, FAKE_UNREG_SHADERS);
            e.mem.set_u32(vt + 0x34, FAKE_UNREG_LIBS);
            let f = e.mem.alloc(0x24);
            e.mem.set_u32(f, vt);
            e.map(0x010a_2000, 0x1000);
            e.mem.set_u32(0x010a_2164 + 0x20, FAKE_UNREG_SHADERS);
            e.mem.set_u32(0x010a_2164 + 0x34, FAKE_UNREG_LIBS);
            let buckets = e.mem.alloc(16);
            let map_vt = e.mem.alloc(0x10);
            e.register(0x00ff_6330, |_, a| (a[1] % 4).into_ret());
            e.mem.set_u32(map_vt + 4, 0x00ff_6330);
            e.mem.set_u32(f + 8, map_vt);
            e.mem.set_u32(f + 0x0c, 4);
            e.mem.set_u32(f + 0x10, buckets);
            if c.word(0) == 1 {
                e.mem.set_u32(SHADER_FACTORY_SINGLETON, f);
                let evt = e.mem.alloc(8);
                e.mem.set_u32(evt + 4, FAKE_DELETE_THIS);
                let entry = e.mem.alloc(0x18);
                e.mem.set_u32(entry, evt);
                e.mem.set_u32(entry + 4, 1);
                let item = e.mem.alloc(12);
                e.mem.set_u32(item + 4, named);
                e.mem.set_u32(item + 8, entry);
                e.mem.set_u32(buckets + (named % 4) * 4, item);
            }
            vec![f]
        })
        .goes_by_address(&[0x00aa_0250])
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00aa_06c0,
        shader_factory::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[MAP_REMOVE_ALL, NI_FREE, NI_SIZED_DELETE])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        init_factory_world(e);
        let f = e.mem.alloc(0x24);
        let buckets = e.mem.alloc(16);
        e.mem.set_u32(f + 0x0c, 4);
        e.mem.set_u32(f + 0x10, buckets);
        vec![f, c.word(0)]
    })
    .run()
    .assert_same();
}
