//! `NiParticleMeshes`'s natives against their translations: the thunks to the lines class, the
//! downward passes, creation, clone, world data, selective update flags, properties, visibility,
//! purge, viewer strings and RTTI.
//!
//! The world: a meshes object whose model data (+0xb8) holds an object at +0x70 with a vtable
//! whose slots hold registered test functions; every callee the functions reach is a double.

use super::math_world::{
    all_viewer_doubles, make_pointer_map, make_rtti, make_stream, object_world,
    register_stream_doubles, FAKE_STREAM_REG_OBJ,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{particle_meshes, NIMAIN};

const CLONE_MAP_SET_AT: u32 = 0x00b5_7ea0;
const POINTER_ASSIGN: u32 = 0x0066_b0d0;
const NOTHING_STUB: u32 = 0x00a8_9af0;
const MATRIX_EQ: u32 = 0x004d_9ae0;
const POINT_DIFFERS: u32 = 0x0043_9090;
const STREAM_GET_OBJECT: u32 = 0x00a6_3430;
const STREAM_GET_COUNT: u32 = 0x00a6_3460;
const FAKE_READ: u32 = 0x0330_0200;
const FAKE_WRITE: u32 = 0x0330_0204;
const FAKE_SAVE_LINK: u32 = 0x0330_0208;
const FAKE_RTTI: u32 = 0x0330_020c;
const FAKE_SET_MODEL: u32 = 0x0330_0210;
const NI_NEW: u32 = 0x00aa_13e0;
const SIZED_DELETE: u32 = 0x00aa_1460;
const AV_OBJECT_NEW: u32 = 0x00a5_aa20;
const PROP_STATE_NEW: u32 = 0x00a8_9ab0;
const AV_UPDATE_DOWNWARD: u32 = 0x00a5_9f90;
const AV_00A59FD0: u32 = 0x00a5_9fd0;
const AV_UPDATE_WORLD: u32 = 0x00a6_8c60;
const AV_UPDATE_PROPERTIES: u32 = 0x00a5_a040;
const FN_00A29680: u32 = 0x00a2_9680;
const AV_DESTRUCT: u32 = 0x00a5_a390;
const AV_SET_SELECTIVE: u32 = 0x00a5_a450;
const AV_UPDATE_PROPERTIES_DOWNWARD: u32 = 0x00a5_a140;
const STATE_DESTRUCT: u32 = 0x00a8_9890;
const STATE_COPY: u32 = 0x00a8_9900;
const SPIN_LOCK_ENTER: u32 = 0x0040_fbf0;
const ARRAY_SET_SIZE: u32 = 0x0096_ad30;
const ARRAY_SET_AT: u32 = 0x0096_ae90;
const MESH_RTTI: u32 = 0x011f_5f64;
const TARGETS: u32 = 0x0330_0000;

/// A meshes object with model data and the object at +0x70, whose vtable's slots hold
/// registered test functions.
fn world(e: &mut Engine) -> (u32, u32, u32) {
    let vtable = e.mem.alloc(0x100);
    for slot in 0..0x40 {
        let target = TARGETS + 4 * slot;
        e.mem.set_u32(vtable + 4 * slot, target);
        e.register(target, |_, _| Ret::default());
    }
    let meshes = e.mem.alloc(0xcc);
    let model = e.mem.alloc(0x80);
    let target = e.mem.alloc(0x70);
    e.mem.set_u32(target, vtable);
    e.mem.set_u32(model + 0x70, target);
    e.mem.set_u32(meshes + 0xb8, model);
    (meshes, model, target)
}

#[test]
fn particle_meshes_get_rtti() {
    Diff::new(entry!(0x00a9_8ec0, particle_meshes::get_rtti() -> Ptr))
        .family(&NIMAIN)
        .run()
        .assert_same();
}

#[test]
fn particle_meshes_save_binary() {
    Diff::new(entry!(
        0x00a7_1d10,
        particle_meshes::save_binary(Ptr<particle_meshes::NiParticleMeshes>, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NOTHING_STUB])
    .control_words(&[MAIN_THREAD])
    .setup(|e, _| {
        object_world(e);
        register_stream_doubles(e);
        e.register(FAKE_WRITE, |_, a| a[2].into_ret());
        e.register(FAKE_SAVE_LINK, |_, _| Ret::default());
        let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        vec![e.mem.alloc(0xcc), stream]
    })
    .run()
    .assert_same();
}

#[test]
fn particle_meshes_register_streamables() {
    Diff::new(entry!(
        0x00a7_4500,
        particle_meshes::register_streamables(Ptr<particle_meshes::NiParticleMeshes>, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        object_world(e);
        let ok = c.word(0);
        let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        e.register_double(FAKE_STREAM_REG_OBJ, move |_, _| ok.into_ret());
        let reg_fn = 0x0330_0214;
        e.register(reg_fn, |_, _| 1u32.into_ret());
        let vt = e.mem.alloc(0x80);
        e.mem.set_u32(vt + 0x54, reg_fn);
        let this = e.mem.alloc(0xcc);
        let data = e.mem.alloc(0x20);
        e.mem.set_u32(data, vt);
        e.mem.set_u32(this + 0xb8, data);
        vec![this, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn particle_meshes_is_equal() {
    Diff::new(entry!(
        0x00a7_4510,
        particle_meshes::is_equal(Ptr<particle_meshes::NiParticleMeshes>, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[0x00aa_10f0, MATRIX_EQ, POINT_DIFFERS])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        object_world(e);
        e.register(MATRIX_EQ, |_, _| 1u32.into_ret());
        e.register(POINT_DIFFERS, |_, _| 0u32.into_ret());
        let rtti = make_rtti(e, b"NiParticleMeshes", 0);
        e.register_double(FAKE_RTTI, move |_, _| rtti.into_ret());
        let eq_fn = 0x0330_0218;
        let same = c.word(0);
        e.register_double(eq_fn, move |_, _| same.into_ret());
        let vt = e.mem.alloc(0x80);
        e.mem.set_u32(vt + 8, FAKE_RTTI);
        e.mem.set_u32(vt + 0x5c, eq_fn);
        let a = e.mem.alloc(0xcc);
        let b = e.mem.alloc(0xcc);
        e.mem.set_u32(a, vt);
        e.mem.set_u32(b, vt);
        let da = e.mem.alloc(0x20);
        let db = e.mem.alloc(0x20);
        e.mem.set_u32(da, vt);
        e.mem.set_u32(db, vt);
        e.mem.set_u32(a + 0xb8, da);
        e.mem.set_u32(b + 0xb8, db);
        vec![a, b]
    })
    .run()
    .assert_same();
}

#[test]
fn particle_meshes_load_binary() {
    Diff::new(entry!(
        0x00a9_8ea0,
        particle_meshes::load_binary(Ptr<particle_meshes::NiParticleMeshes>, Ptr)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .setup(|e, _| {
        object_world(e);
        register_stream_doubles(e);
        e.register(FAKE_READ, |_, a| a[2].into_ret());
        let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        vec![e.mem.alloc(0xcc), stream]
    })
    .run()
    .assert_same();
}

#[test]
fn particle_meshes_link_object() {
    Diff::new(entry!(
        0x00a9_8eb0,
        particle_meshes::link_object(Ptr<particle_meshes::NiParticleMeshes>, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NOTHING_STUB, POINTER_ASSIGN])
    .control_words(&[MAIN_THREAD])
    .setup(|e, _| {
        object_world(e);
        e.register(STREAM_GET_COUNT, |_, _| 0u32.into_ret());
        e.register(STREAM_GET_OBJECT, |_, _| 0u32.into_ret());
        let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        vec![e.mem.alloc(0xcc), stream]
    })
    .run()
    .assert_same();
}

#[test]
fn particle_meshes_copy_members() {
    Diff::new(entry!(
        0x00a9_b140,
        particle_meshes::copy_members(Ptr<particle_meshes::NiParticleMeshes>, Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[CLONE_MAP_SET_AT])
    .control_words(&[MAIN_THREAD])
    .setup(|e, _| {
        object_world(e);
        e.register(CLONE_MAP_SET_AT, |_, _| Ret::default());
        e.register(FAKE_SET_MODEL, |_, _| Ret::default());
        let vt = e.mem.alloc(0x100);
        e.mem.set_u32(vt + 0xe4, FAKE_SET_MODEL);
        let this = e.mem.alloc(0xcc);
        let clone = e.mem.alloc(0xcc);
        e.mem.set_u32(clone, vt);
        let cloning = e.mem.alloc(0x10);
        let map = make_pointer_map(e, &[]);
        e.mem.set_u32(cloning, map);
        vec![this, clone, cloning]
    })
    .run()
    .assert_same();
}

/// The setup shared by the downward-pass Diffs.
fn downward_setup(e: &mut Engine, c: &Case) -> Vec<u32> {
    e.register(AV_UPDATE_DOWNWARD, |_, _| Ret::default());
    e.register(AV_00A59FD0, |_, _| Ret::default());
    let this = e.mem.alloc(0xcc);
    let data = e.mem.alloc(0xc);
    e.mem.set_u32(data, c.f32(0).to_bits());
    e.mem.set_u8(data + 4, c.word(1).to_le_bytes()[0]);
    vec![this, data, 7]
}

#[test]
fn particle_meshes_update_downward_pass() {
    Diff::new(entry!(
        0x00a9_8e30,
        particle_meshes::update_downward_pass(Ptr<particle_meshes::NiParticleMeshes>, Ptr, u32)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[0x00a5_9f90])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::F32, Input::Word])
    .setup(downward_setup)
    .run()
    .assert_same();
}

#[test]
fn particle_meshes_fn_00a98e50() {
    Diff::new(entry!(
        0x00a9_8e50,
        particle_meshes::fn_00a98e50(Ptr<particle_meshes::NiParticleMeshes>, Ptr, u32)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[0x00a5_9fd0])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::F32, Input::Word])
    .setup(downward_setup)
    .run()
    .assert_same();
}

#[test]
fn particle_meshes_create() {
    Diff::new(entry!(
        0x00a9_8e70,
        particle_meshes::create() -> Ptr<particle_meshes::NiParticleMeshes>
    ))
    .family(&NIMAIN)
    .goes_by_address(&[0x00aa_13e0, AV_OBJECT_NEW, PROP_STATE_NEW])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        object_world(e);
        if c.word(0) == 1 {
            e.register(NI_NEW, |e, a| e.mem.alloc(a[0]).into_ret());
        } else {
            e.register(NI_NEW, |_, _| 0u32.into_ret());
        }
        e.register(AV_OBJECT_NEW, |_, a| a[0].into_ret());
        e.register(PROP_STATE_NEW, |_, a| a[0].into_ret());
        vec![]
    })
    .run()
    .assert_same();
}

#[test]
fn particle_meshes_scalar_deleting_destructor() {
    Diff::new(entry!(
        0x00a9_8ed0,
        particle_meshes::scalar_deleting_destructor(
            Ptr<particle_meshes::NiParticleMeshes>,
            u32,
        )
            -> Ptr<particle_meshes::NiParticleMeshes>
    ))
    .family(&NIMAIN)
    .goes_by_address(&[SIZED_DELETE, STATE_DESTRUCT, AV_DESTRUCT])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        object_world(e);
        e.register(STATE_DESTRUCT, |_, _| Ret::default());
        e.register(AV_DESTRUCT, |_, _| Ret::default());
        e.register(SIZED_DELETE, |_, _| Ret::default());
        let this = e.mem.alloc(0xcc);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn particle_meshes_create_clone() {
    Diff::new(entry!(
        0x00a9_8f00,
        particle_meshes::create_clone(
            Ptr<particle_meshes::NiParticleMeshes>,
            Ptr,
        ) -> Ptr<particle_meshes::NiParticleMeshes>
    ))
    .family(&NIMAIN)
    .goes_by_address(&[0x00aa_13e0, CLONE_MAP_SET_AT, AV_OBJECT_NEW, PROP_STATE_NEW])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .expect_stops(|c| c.word(0) == 0)
    .setup(|e, c| {
        object_world(e);
        if c.word(0) == 1 {
            e.register(NI_NEW, |e, a| e.mem.alloc(a[0]).into_ret());
        } else {
            e.register(NI_NEW, |_, _| 0u32.into_ret());
        }
        e.register(AV_OBJECT_NEW, |_, a| a[0].into_ret());
        e.register(PROP_STATE_NEW, |_, a| a[0].into_ret());
        e.register(CLONE_MAP_SET_AT, |_, _| Ret::default());
        e.register(FAKE_SET_MODEL, |_, _| Ret::default());
        let mut slots = vec![0u32; 0x40];
        slots[0xe4 / 4] = FAKE_SET_MODEL;
        e.put_vtable(0x010a_0a6c, &slots);
        let this = e.mem.alloc(0xcc);
        let cloning = e.mem.alloc(0x10);
        let map = make_pointer_map(e, &[]);
        e.mem.set_u32(cloning, map);
        vec![this, cloning]
    })
    .run()
    .assert_same();
}

#[test]
fn particle_meshes_update_world_data() {
    Diff::new(entry!(
        0x00a9_8f60,
        particle_meshes::update_world_data(Ptr<particle_meshes::NiParticleMeshes>, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[0x00a2_9680, 0x00a5_a040, 0x00a6_8c60])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::F32, Input::Flag])
    .setup(|e, c| {
        e.register(AV_UPDATE_WORLD, |_, _| Ret::default());
        e.register(AV_UPDATE_PROPERTIES, |_, _| Ret::default());
        e.register(FN_00A29680, |_, _| Ret::default());
        let (meshes, model, _) = world(e);
        for word in 0..9 {
            e.mem.set_u32(meshes + 0x68 + 4 * word, 0x100 + word);
        }
        for (i, offset) in [0x8cu32, 0x90, 0x94].iter().enumerate() {
            e.mem.set_u32(meshes + offset, 0x200 + i as u32);
        }
        e.mem.set_u32(meshes + 0x98, c.f32(0).to_bits());
        e.mem.set_u8(model + 0x74, c.word(1).to_le_bytes()[0] & 1);
        vec![meshes, 0x77]
    })
    .run()
    .assert_same();
}

#[test]
fn particle_meshes_selective_update_flags() {
    Diff::new(entry!(
        0x00a9_9000,
        particle_meshes::set_selective_update_flags(
            Ptr<particle_meshes::NiParticleMeshes>,
            u32,
            u32,
            Ptr,
        )
    ))
    .family(&NIMAIN)
    .goes_by_address(&[AV_SET_SELECTIVE])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag, Input::Word])
    .setup(|e, c| {
        e.register(AV_SET_SELECTIVE, |_, _| Ret::default());
        let (meshes, _, target) = world(e);
        e.mem.set_u32(target + 0x30, 0xff);
        let rigid = e.mem.alloc(4);
        e.mem.set_u32(rigid, 0x0101_0101);
        vec![meshes, c.word(0), c.word(1), rigid]
    })
    .run()
    .assert_same();
}

#[test]
fn particle_meshes_update_properties_downward() {
    Diff::new(entry!(
        0x00a9_9040,
        particle_meshes::update_properties_downward(Ptr<particle_meshes::NiParticleMeshes>, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[AV_UPDATE_PROPERTIES_DOWNWARD, STATE_COPY, SPIN_LOCK_ENTER])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Word])
    .setup(|e, c| {
        object_world(e);
        e.register(AV_UPDATE_PROPERTIES_DOWNWARD, |_, _| Ret::default());
        e.register(STATE_COPY, |_, _| Ret::default());
        e.register(SPIN_LOCK_ENTER, |e, a| {
            e.mem.set_u32(a[0], 1);
            let cnt = e.mem.u32(a[0] + 4).wrapping_add(1);
            e.mem.set_u32(a[0] + 4, cnt);
            Ret::default()
        });
        let (meshes, _, target) = world(e);
        let vt = e.mem.u32(target);
        e.mem.set_u32(meshes, vt);
        e.mem.set_u32(meshes + 0x9c, 0x1234);
        vec![meshes, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn particle_meshes_on_visible() {
    Diff::new(entry!(
        0x00a9_9070,
        particle_meshes::on_visible(Ptr<particle_meshes::NiParticleMeshes>, Ptr)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Word])
    .setup(|e, c| {
        let (meshes, _, _) = world(e);
        vec![meshes, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn particle_meshes_purge_renderer_data() {
    Diff::new(entry!(
        0x00a9_9090,
        particle_meshes::purge_renderer_data(Ptr<particle_meshes::NiParticleMeshes>, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[0x00a5_9d30])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let (meshes, model, target) = world(e);
        let vt = e.mem.u32(target);
        let renderer = e.mem.alloc(0x10);
        e.mem.set_u32(renderer, vt);
        match c.word(0) {
            1 => e.mem.set_u32(model + 0x70, 0),
            2 => e.mem.set_u32(meshes + 0xb8, 0),
            _ => (),
        }
        vec![meshes, renderer]
    })
    .run()
    .assert_same();
}

#[test]
fn particle_meshes_get_viewer_strings() {
    Diff::new(entry!(
        0x00a9_90c0,
        particle_meshes::get_viewer_strings(Ptr<particle_meshes::NiParticleMeshes>, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[0x0096_ae90, 0x00aa_1070])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        object_world(e);
        all_viewer_doubles(e);
        e.register(0x00aa_1070, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
        e.register(0x00a3_05b0, |_, _| Ret::default());
        e.mem.set_u32(MESH_RTTI, 0x5151_0abc);
        e.register(ARRAY_SET_SIZE, |_, _| Ret::default());
        e.register(ARRAY_SET_AT, |_, _| Ret::default());
        let this = e.mem.alloc(0xcc);
        let strings = e.mem.alloc(0x10);
        let (capacity, size) = if c.word(0) == 0 { (3u16, 3u16) } else { (4, 1) };
        e.mem.set_u16(strings + 8, capacity);
        e.mem.set_u16(strings + 0xa, size);
        e.mem.set_u16(strings + 0xe, 2);
        vec![this, strings]
    })
    .run()
    .assert_same();
}
