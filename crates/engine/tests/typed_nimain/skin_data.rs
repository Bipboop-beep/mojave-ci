//! Differential tests for `NiSkinData` (`gamebryo-033`, 9 functions).

use super::math_world::{make_rtti, make_stream, object_world, register_stream_doubles};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::nimain::{skin_data, NIMAIN};
use std::cell::RefCell;
use std::rc::Rc;

const NI_NEW: u32 = 0x00aa_13e0;
const NI_SIZED_DELETE: u32 = 0x00aa_1460;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_MANAGER_DEALLOCATE: u32 = 0x00aa_4060;
const CONSTRUCT_ARRAY: u32 = 0x0040_1050;
const NOTHING_STUB: u32 = 0x00a8_9af0;
const POINTER_ASSIGN: u32 = 0x0066_b0d0;
const FREE_BONE_VERTICES: u32 = 0x00a8_4ca0;
const TRANSFORM_SAVE: u32 = 0x00a8_6cd0;
const BOUND_DIFFERS: u32 = 0x00a9_26b0;
const BOUND_COMPUTE: u32 = 0x00a7_ee30;
const BOUND_UPDATE: u32 = 0x00a7_fdd0;
const NI_STRICMP: u32 = 0x00aa_1360;
const MATRIX_EQ: u32 = 0x004d_9ae0;
const POINT_DIFFERS: u32 = 0x0043_9090;
const SPHERE_LOAD_BINARY: u32 = 0x00a6_9ac0;
const SPHERE_SAVE_BINARY: u32 = 0x00eb_5410;
const SET_LAST_ERROR: u32 = 0x00a6_32e0;
const SPRINTF: u32 = 0x00ec_623a;
const MESSAGE_CALLBACK: u32 = 0x011a_c2ac;

const FAKE_READ: u32 = 0x00ff_6480;
const FAKE_WRITE: u32 = 0x00ff_6484;
const FAKE_SAVE_LINK: u32 = 0x00ff_6488;
const FAKE_GET_RTTI: u32 = 0x00ff_648c;
const FAKE_DELETE_THIS: u32 = 0x00ff_6490;
const FAKE_MSG_CB: u32 = 0x00ff_6494;

fn setup_skin_data_world(e: &mut Engine) {
    object_world(e);
    register_stream_doubles(e);
    e.map(0x011a_c000, 0x1000);
    e.register(NI_NEW, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
    e.register(NI_SIZED_DELETE, |_, _| Ret::default());
    e.register(MEMORY_MANAGER_ALLOCATE, |e, a| {
        e.mem.alloc(a[1].max(1)).into_ret()
    });
    e.register(MEMORY_MANAGER_DEALLOCATE, |_, _| Ret::default());
    e.register(CONSTRUCT_ARRAY, |_, _| Ret::default());
    e.register(NOTHING_STUB, |_, _| Ret::default());
    e.register(POINTER_ASSIGN, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        a[0].into_ret()
    });
    e.register(FREE_BONE_VERTICES, |_, _| Ret::default());
    e.register(TRANSFORM_SAVE, |_, _| Ret::default());
    e.register(SPHERE_LOAD_BINARY, |_, _| Ret::default());
    e.register(SPHERE_SAVE_BINARY, |_, _| Ret::default());
    e.register(SET_LAST_ERROR, |_, _| Ret::default());
    e.register(SPRINTF, |_, _| 0u32.into_ret());
    e.register(FAKE_DELETE_THIS, |_, _| Ret::default());
    e.register(FAKE_MSG_CB, |_, _| Ret::default());
}

#[test]
fn skin_data_rtti_factory_link_destructor_and_realloc() {
    Diff::new(entry!(0x00a8_4d20, skin_data::get_rtti() -> Ptr))
        .family(&NIMAIN)
        .run()
        .assert_same();

    Diff::new(entry!(0x00a8_4d30, skin_data::create_object() -> Ptr))
        .family(&NIMAIN)
        .goes_by_address(&[NI_NEW])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            setup_skin_data_world(e);
            if c.word(0) == 0 {
                e.register(NI_NEW, |_, _| 0u32.into_ret());
            }
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a8_4ce0, skin_data::link_object(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[NOTHING_STUB, POINTER_ASSIGN])
        .inputs(&[Input::Of(&[0x0400_0000, 0x0a00_0000, 0x0a01_0065])])
        .setup(|e, c| {
            setup_skin_data_world(e);
            e.register(0x00a6_3430, |_, _| Ret::default());
            let stream = make_stream(e, c.word(0), FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            vec![e.mem.alloc(0x48), stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a8_4ef0,
        skin_data::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[FREE_BONE_VERTICES, NI_SIZED_DELETE])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_skin_data_world(e);
        let this = e.mem.alloc(0x48);
        if c.word(0) >= 1 {
            let pvt = e.mem.alloc(8);
            e.mem.set_u32(pvt + 4, FAKE_DELETE_THIS);
            let part = e.mem.alloc(0x10);
            e.mem.set_u32(part, pvt);
            e.mem.set_u32(part + 4, if c.word(0) == 1 { 1 } else { 2 });
            e.mem.set_u32(this + 8, part);
        }
        vec![this, c.word(0) & 1]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a8_4e70, skin_data::point3_set_realloc(Ptr, u32)))
        .family(&NIMAIN)
        .inputs(&[Input::Of(&[0, 1, 3])])
        .setup(|e, c| {
            setup_skin_data_world(e);
            let set = e.mem.alloc(12);
            let arr = e.mem.alloc(12);
            e.mem.set_f32(arr, 1.5);
            e.mem.set_u32(set, arr);
            e.mem.set_u32(set + 4, 1);
            e.mem.set_u32(set + 8, 1);
            vec![set, c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn skin_data_is_equal_streaming_and_bone_bounds() {
    Diff::new(entry!(
        0x00a8_4d70,
        skin_data::is_equal(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[MATRIX_EQ, POINT_DIFFERS, BOUND_DIFFERS])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, c| {
        setup_skin_data_world(e);
        let rtti = make_rtti(e, b"NiSkinData", 0);
        e.register_double(FAKE_GET_RTTI, move |_, _| rtti.into_ret());
        e.register(MATRIX_EQ, |_, _| 1u32.into_ret());
        e.register(POINT_DIFFERS, |_, _| 0u32.into_ret());
        let bdiff = u32::from(c.word(0) == 2);
        e.register_double(BOUND_DIFFERS, move |_, _| bdiff.into_ret());
        let vt = e.mem.alloc(0x10);
        e.mem.set_u32(vt + 8, FAKE_GET_RTTI);
        let mk = |e: &mut Engine, vidx: u16, w: f32| {
            let s = e.mem.alloc(0x48);
            e.mem.set_u32(s, vt);
            e.mem.set_f32(s + 0x0c + 0x30, 1.0);
            let bd = e.mem.alloc(0x4c);
            e.mem.set_f32(bd + 0x30, 1.0);
            let vd = e.mem.alloc(8);
            e.mem.set_u16(vd, vidx);
            e.mem.set_f32(vd + 4, w);
            e.mem.set_u32(bd + 0x44, vd);
            e.mem.set_u16(bd + 0x48, 1);
            e.mem.set_u32(s + 0x40, bd);
            e.mem.set_u32(s + 0x44, 1);
            s
        };
        let a = mk(e, 3, 0.5);
        let b = match c.word(0) {
            1 => {
                let s = mk(e, 3, 0.5);
                e.mem.set_u32(s + 0x44, 2);
                s
            }
            3 => mk(e, 4, 0.5),
            4 => mk(e, 3, f32::NAN),
            5 => mk(e, 3, 0.75),
            _ => mk(e, 3, 0.5),
        };
        vec![a, if c.word(0) == 0 { 0 } else { b }]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a8_4f50, skin_data::load_binary(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[CONSTRUCT_ARRAY, NI_STRICMP, SPHERE_LOAD_BINARY])
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            setup_skin_data_world(e);
            let stricmp_res = if c.word(0) == 1 { 1i32 } else { 0i32 };
            e.register_double(NI_STRICMP, move |_, _| stricmp_res.into_ret());
            e.mem.set_u32(MESSAGE_CALLBACK, FAKE_MSG_CB);
            let version = match c.word(0) {
                0 => 0x0401_0009u32, // pre-4.1.0.13 + extra dropped byte
                1 => 0x0a01_0065u32, // has_weights=1 + warning path
                _ => 0x0a01_0065u32, // has_weights=0
            };
            let has_w: u8 = if c.word(0) == 2 { 0 } else { 1 };
            let read_calls = Rc::new(RefCell::new(0u32));
            let rc = Rc::clone(&read_calls);
            e.register_double(FAKE_READ, move |e, a| {
                let mut n = rc.borrow_mut();
                *n += 1;
                match a[2] {
                    1 => e.mem.set_u8(a[1], has_w),
                    2 => e.mem.set_u16(a[1], 1),
                    4 => e.mem.set_u32(a[1], 1),
                    _ => {
                        for i in 0..a[2] {
                            e.mem.set_u8(a[1] + i, 0);
                        }
                    }
                }
                a[2].into_ret()
            });
            let stream = make_stream(e, version, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            if c.word(0) == 1 {
                e.mem.set_u32(stream + 0xdc, 5); // user_version < 11
                e.mem.set_u8(stream + 8, b'a');
            } else {
                e.mem.set_u32(stream + 0xdc, 11);
            }
            vec![
                super::math_world::stream_object(e, 0x48, b"NiSkinData"),
                stream,
            ]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a8_5250, skin_data::save_binary(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[NOTHING_STUB, TRANSFORM_SAVE, SPHERE_SAVE_BINARY])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            setup_skin_data_world(e);
            e.register(FAKE_WRITE, |_, a| a[2].into_ret());
            let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            let this = e.mem.alloc(0x48);
            let bd = e.mem.alloc(0x4c);
            if c.word(0) != 0 {
                let vd = e.mem.alloc(8);
                e.mem.set_u16(vd, 2);
                e.mem.set_f32(vd + 4, 0.5);
                e.mem.set_u32(bd + 0x44, vd);
                e.mem.set_u16(bd + 0x48, 1);
            }
            e.mem.set_u32(this + 0x40, bd);
            e.mem.set_u32(this + 0x44, 1);
            vec![this, stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a8_53c0,
        skin_data::compute_bone_bounds(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[BOUND_COMPUTE, BOUND_UPDATE])
    .setup(|e, _| {
        setup_skin_data_world(e);
        e.register(BOUND_COMPUTE, |_, _| Ret::default());
        e.register(BOUND_UPDATE, |_, _| Ret::default());
        let this = e.mem.alloc(0x48);
        let bd = e.mem.alloc(0x4c);
        let vd = e.mem.alloc(16);
        e.mem.set_u16(vd, 0);
        e.mem.set_u16(vd + 8, 1);
        e.mem.set_u32(bd + 0x44, vd);
        e.mem.set_u16(bd + 0x48, 2);
        e.mem.set_u32(this + 0x40, bd);
        e.mem.set_u32(this + 0x44, 1);
        let positions = e.mem.alloc(24);
        e.mem.set_f32(positions, 1.0);
        e.mem.set_f32(positions + 12, 2.0);
        vec![this, positions]
    })
    .run()
    .assert_same();
}
