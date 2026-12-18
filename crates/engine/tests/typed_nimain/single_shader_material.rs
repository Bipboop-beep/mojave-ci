//! Differential tests for `NiSingleShaderMaterial` (`gamebryo-033`, 7 functions).

use super::math_world::object_world;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::nimain::{single_shader_material, NIMAIN};

const SHADER_FACTORY_SINGLETON: u32 = 0x011f_6044;
const EMPTY_FIXED_STRING: u32 = 0x0109_b220;

const NI_NEW: u32 = 0x00aa_13e0;
const NI_SIZED_DELETE: u32 = 0x00aa_1460;
const FIXED_STRING_FROM: u32 = 0x00a5_b690;
const MATERIAL_DESTRUCT: u32 = 0x00a8_f810;
const MATERIAL_FIND: u32 = 0x00a8_fe20;
const MAP_SET_AT: u32 = 0x00a6_e980;
const SHADER_NAME_ADDRESS: u32 = 0x00a6_2660;
const SHADER_IMPLEMENTATION: u32 = 0x00cc_0760;

const FAKE_RETRIEVE: u32 = 0x00ff_6340;
const FAKE_IS_DEFAULT: u32 = 0x00ff_6344;
const FAKE_IS_INIT: u32 = 0x00ff_6348;
const FAKE_DO_INIT: u32 = 0x00ff_634c;
const FAKE_DELETE_THIS: u32 = 0x00ff_6350;

fn setup_material_world(e: &mut Engine) -> (u32, u32) {
    object_world(e);
    e.map(0x0109_b000, 0x1000);
    e.map(0x011f_6000, 0x1000);
    let empty = e.mem.alloc(16) + 8;
    let named = e.mem.alloc(16) + 8;
    e.mem.set_u32(named - 8, 5);
    e.mem.set_u32(EMPTY_FIXED_STRING, empty);
    e.register(NI_NEW, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
    e.register(NI_SIZED_DELETE, |_, _| Ret::default());
    e.register_double(FIXED_STRING_FROM, move |_, _| named.into_ret());
    e.register(MATERIAL_DESTRUCT, |_, _| Ret::default());
    e.register(MAP_SET_AT, |_, _| Ret::default());
    e.register(FAKE_DELETE_THIS, |_, _| Ret::default());
    (empty, named)
}

#[test]
fn single_shader_material_rtti_construct_and_queries() {
    Diff::new(entry!(0x00aa_06e0, single_shader_material::get_rtti() -> Ptr))
        .family(&NIMAIN)
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00aa_06f0,
        single_shader_material::construct(Ptr, Ptr, Ptr, u8) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[MAP_SET_AT])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let (_empty, named) = setup_material_world(e);
        let svt = e.mem.alloc(0x10);
        e.mem.set_u32(svt + 4, FAKE_DELETE_THIS);
        let shader = e.mem.alloc(0x14);
        e.mem.set_u32(shader, svt);
        let ret_shader = if c.word(0) == 2 { shader } else { 0 };
        e.register_double(FAKE_RETRIEVE, move |_, _| ret_shader.into_ret());
        let fvt = e.mem.alloc(0x30);
        e.mem.set_u32(fvt + 8, FAKE_RETRIEVE);
        let factory = e.mem.alloc(0x24);
        e.mem.set_u32(factory, fvt);
        e.mem.set_u32(SHADER_FACTORY_SINGLETON, factory);
        let this = e.mem.alloc(0x18);
        let name_slot = e.mem.alloc(4);
        e.mem.set_u32(name_slot, named);
        let shader_name = if c.word(0) == 0 { 0 } else { named };
        let load = u32::from(c.word(0) != 0);
        vec![this, name_slot, shader_name, load]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00aa_0770,
        single_shader_material::is_shader_current(Ptr, Ptr, u32, u32, u32, u32, u32) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[SHADER_NAME_ADDRESS])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let (empty, named) = setup_material_world(e);
        e.register(SHADER_NAME_ADDRESS, |_, a| (a[0] + 8).into_ret());
        let this = e.mem.alloc(0x18);
        e.mem.set_u32(this + 0x0c, named);
        let shader = if c.word(0) == 0 {
            0
        } else {
            let s = e.mem.alloc(0x14);
            e.mem
                .set_u32(s + 8, if c.word(0) == 1 { named } else { empty });
            s
        };
        vec![this, shader, 0, 0, 0, 0, 0]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00aa_07a0,
        single_shader_material::get_current_shader(Ptr, u32, u32, u32, u32, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .goes_by_address(&[0x00cc_0760])
    .setup(|e, c| {
        let (_empty, named) = setup_material_world(e);
        let this = e.mem.alloc(0x18);
        e.mem.set_u32(this + 0x0c, named);
        let cached = e.mem.alloc(0x14);
        e.register(SHADER_IMPLEMENTATION, |_, _| 7u32.into_ret());
        let svt = e.mem.alloc(0x54);
        let is_init = u32::from(c.word(0) == 4);
        let do_init = u32::from(c.word(0) == 5);
        e.register_double(FAKE_IS_INIT, move |_, _| is_init.into_ret());
        e.register_double(FAKE_DO_INIT, move |_, _| do_init.into_ret());
        e.mem.set_u32(svt + 0x48, FAKE_IS_INIT);
        e.mem.set_u32(svt + 0x4c, FAKE_DO_INIT);
        let retrieved = e.mem.alloc(0x14);
        e.mem.set_u32(retrieved, svt);
        let ret_ptr = if c.word(0) == 3 { 0 } else { retrieved };
        e.register_double(FAKE_RETRIEVE, move |_, _| ret_ptr.into_ret());
        let is_def = u32::from(c.word(0) == 1);
        e.register_double(FAKE_IS_DEFAULT, move |_, _| is_def.into_ret());
        let fvt = e.mem.alloc(0x30);
        e.mem.set_u32(fvt + 8, FAKE_RETRIEVE);
        e.mem.set_u32(fvt + 0x24, FAKE_IS_DEFAULT);
        let factory = e.mem.alloc(0x24);
        e.mem.set_u32(factory, fvt);
        if c.word(0) != 2 {
            e.mem.set_u32(SHADER_FACTORY_SINGLETON, factory);
        }
        let imp = match c.word(0) {
            0 => {
                e.mem.set_u32(this + 0x10, cached);
                7
            }
            1 | 2 => {
                e.mem.set_u32(this + 0x10, cached);
                u32::MAX
            }
            _ => 3,
        };
        vec![this, 0, 0, 0, 0, imp]
    })
    .run()
    .assert_same();
}

#[test]
fn single_shader_material_unload_destructor_and_create() {
    Diff::new(entry!(
        0x00aa_0830,
        single_shader_material::unload_shaders(Ptr)
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_material_world(e);
        let svt = e.mem.alloc(0x10);
        e.mem.set_u32(svt + 4, FAKE_DELETE_THIS);
        let shader = e.mem.alloc(0x14);
        e.mem.set_u32(shader, svt);
        e.mem.set_u32(shader + 4, 1);
        let this = e.mem.alloc(0x18);
        e.mem
            .set_u32(this + 0x10, if c.word(0) == 0 { 0 } else { shader });
        e.mem.set_u8(this + 0x14, u8::from(c.word(0) == 1));
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00aa_0870,
        single_shader_material::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[MATERIAL_DESTRUCT, NI_SIZED_DELETE])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        let (_empty, named) = setup_material_world(e);
        let svt = e.mem.alloc(0x10);
        e.mem.set_u32(svt + 4, FAKE_DELETE_THIS);
        let shader = e.mem.alloc(0x14);
        e.mem.set_u32(shader, svt);
        e.mem.set_u32(shader + 4, 1);
        let this = e.mem.alloc(0x18);
        e.mem.set_u32(this + 0x0c, named);
        e.mem
            .set_u32(this + 0x10, if c.word(0) == 1 { shader } else { 0 });
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00aa_08d0,
        single_shader_material::create(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[MATERIAL_FIND, NI_NEW, MAP_SET_AT])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let (_empty, named) = setup_material_world(e);
        let found = if c.word(0) == 0 { 0x6666_7777u32 } else { 0 };
        e.register_double(MATERIAL_FIND, move |_, _| found.into_ret());
        if c.word(0) == 1 {
            e.register(NI_NEW, |_, _| 0u32.into_ret());
        }
        vec![named, 0]
    })
    .run()
    .assert_same();
}
