//! Differential tests for `NiShader`, `NiShaderDeclaration`, `NiShaderLibrary`, and
//! `NiShaderLibraryDesc` (`gamebryo-033`, 13 functions).

use super::math_world::object_world;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::nimain::{shader, NIMAIN};

const NI_SIZED_DELETE: u32 = 0x00aa_1460;
const EMPTY_FIXED_STRING: u32 = 0x0109_b220;

#[test]
fn shader_rtti_init_and_stubs() {
    Diff::new(entry!(0x00a8_f480, shader::get_rtti() -> Ptr))
        .family(&NIMAIN)
        .run()
        .assert_same();

    Diff::new(entry!(0x00a8_f3d0, shader::initialize(Ptr) -> bool))
        .family(&NIMAIN)
        .setup(|e, _| vec![e.mem.alloc(0x14)])
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a8_f3e0,
        shader::stub_ret_0_7(Ptr, u32, u32, u32, u32, u32, u32, u32) -> u32
    ))
    .family(&NIMAIN)
    .setup(|_, _| vec![0, 1, 2, 3, 4, 5, 6, 7])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_f3f0,
        shader::stub_ret_0_8(Ptr, u32, u32, u32, u32, u32, u32, u32, u32) -> u32
    ))
    .family(&NIMAIN)
    .setup(|_, _| vec![0, 1, 2, 3, 4, 5, 6, 7, 8])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_f400,
        shader::prepare_geometry_for_rendering(Ptr, u32, u32, u32, u32) -> u32
    ))
    .family(&NIMAIN)
    .setup(|_, _| vec![0, 1, 2, 3, 4])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_f410,
        shader::stub_ret_0_2(Ptr, u32, u32) -> u32
    ))
    .family(&NIMAIN)
    .setup(|_, _| vec![0, 1, 2])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_f420,
        shader::set_alpha_override(Ptr, u32, u32, u32, u32, u32, u32) -> bool
    ))
    .family(&NIMAIN)
    .setup(|_, _| vec![0, 1, 2, 3, 4, 5, 6])
    .run()
    .assert_same();
}

#[test]
fn shader_destructors_and_library_accessors() {
    Diff::new(entry!(0x00a8_f490, shader::destruct(Ptr)))
        .family(&NIMAIN)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            object_world(e);
            e.map(0x0109_b000, 0x1000);
            let empty = e.mem.alloc(16) + 8;
            let named = e.mem.alloc(16) + 8;
            e.mem.set_u32(named - 8, 3);
            e.mem.set_u32(EMPTY_FIXED_STRING, empty);
            let this = e.mem.alloc(0x14);
            e.mem
                .set_u32(this + 8, if c.word(0) != 0 { named } else { empty });
            vec![this]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a8_f4d0,
        shader::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_SIZED_DELETE])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        object_world(e);
        e.map(0x0109_b000, 0x1000);
        e.register(NI_SIZED_DELETE, |_, _| Ret::default());
        let empty = e.mem.alloc(16) + 8;
        let named = e.mem.alloc(16) + 8;
        e.mem.set_u32(named - 8, 2);
        e.mem.set_u32(EMPTY_FIXED_STRING, empty);
        let this = e.mem.alloc(0x14);
        e.mem
            .set_u32(this + 8, if c.word(0) & 2 != 0 { named } else { empty });
        vec![this, c.word(0) & 1]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00ee_88e0,
        shader::declaration_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_SIZED_DELETE])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        object_world(e);
        e.register(NI_SIZED_DELETE, |_, _| Ret::default());
        let this = e.mem.alloc(8);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00d4_7a30, shader::library_get_name(Ptr) -> u32))
        .family(&NIMAIN)
        .setup(|e, _| {
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this + 8, 0x1234_5678);
            vec![this]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a9_ffd0,
        shader::library_desc_get_shader_count(Ptr) -> u32
    ))
    .family(&NIMAIN)
    .setup(|e, _| {
        let desc = e.mem.alloc(0x48);
        e.mem.set_u32(desc + 0x44, 0xffff_0005);
        vec![desc]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_ffe0,
        shader::library_desc_get_shader_desc(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        let desc = e.mem.alloc(0x48);
        let arr = e.mem.alloc(8);
        e.mem.set_u32(arr, 0x1111_2222);
        e.mem.set_u32(arr + 4, 0x3333_4444);
        e.mem.set_u32(desc + 0x3c, arr);
        vec![desc, c.word(0)]
    })
    .run()
    .assert_same();
}
