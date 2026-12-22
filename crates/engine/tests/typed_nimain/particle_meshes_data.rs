//! `NiParticleMeshesData`'s natives against their translations: load/save, the active vertex
//! count, streamables, equality, RTTI, constructor and destructor, particle removal, the mesh
//! update, creation, link and viewer strings.
//!
//! The world: a mesh node with a vtable of registered test functions, counted refcounts via
//! the interlocked doubles, and the particles-data base functions as doubles.

use super::math_world::{
    all_viewer_doubles, make_rtti, make_stream, object_world, FAKE_STREAM_REG_OBJ,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::{MAIN_THREAD, OTHER_THREADS};
use engine_typed::nimain::{particle_meshes_data, NIMAIN};

const RTTI: u32 = 0x011f_5f0c;
const PARTICLES_DATA_REMOVE: u32 = 0x00a9_64c0;
const PARTICLES_DATA_DESTRUCTOR: u32 = 0x00a9_6800;
const NOTHING_STUB: u32 = 0x00a8_9af0;
const BOUNDS_DIFFER: u32 = 0x00a9_26b0;
const FAKE_RTTI: u32 = 0x0330_0008;
const FAKE_READ: u32 = 0x0330_0100;
const FAKE_WRITE: u32 = 0x0330_0104;
const FAKE_SAVE_LINK: u32 = 0x0330_0108;
const ALLOCATE: u32 = 0x00aa_13e0;
const NODE_CONSTRUCTOR: u32 = 0x00a5_ecb0;
const QUATERNION_TO_ROTATION: u32 = 0x004f_0180;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const ARRAY_SET_SIZE: u32 = 0x0096_ad30;
const ARRAY_SET_AT: u32 = 0x0096_ae90;
const SIZED_DELETE: u32 = 0x00aa_1460;
const GEOMETRY_DATA_LOAD: u32 = 0x00a6_7ea0;
const NI_ALLOC: u32 = 0x00aa_1070;
const READ_FLOATS: u32 = 0x00a4_1770;
const MEMSET: u32 = 0x00ec_61c0;
const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
const GEOMETRY_DATA_SAVE: u32 = 0x00a6_8520;

/// The vtable slots of the mesh node this file uses, and the target registered for each.
const SLOTS: &[(u32, u32)] = &[
    (0x04, 0x0330_0004),
    (0x30, 0x0330_0030),
    (0x54, 0x0330_0054),
    (0x5c, 0x0330_005c),
    (0xec, 0x0330_00ec),
    (0xf0, 0x0330_00f0),
    (0xf8, 0x0330_00f8),
];

fn counting(e: &mut Engine) {
    e.map(0x011f_4000, 0x1000);
    e.register(INTERLOCKED_INCREMENT, |e, a| {
        let value = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], value);
        value.into_ret()
    });
    e.register(INTERLOCKED_DECREMENT, |e, a| {
        let value = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], value);
        value.into_ret()
    });
}

/// The mesh node (count 1) with the slots above, each target a default double.
fn node(e: &mut Engine) -> u32 {
    let vtable = e.mem.alloc(0x200);
    for (slot, target) in SLOTS {
        e.mem.set_u32(vtable + slot, *target);
        e.register(*target, |_, _| Ret::default());
    }
    let node = e.mem.alloc(0xb0);
    e.mem.set_u32(node, vtable);
    e.mem.set_u32(node + 4, 1);
    node
}

/// A data object: the node at +0x70, the active count and vertex count.
fn data(e: &mut Engine, active: u16, vertices: u16) -> (u32, u32) {
    let node = node(e);
    let this = e.mem.alloc(0x78);
    e.mem.set_u16(this + 0x50, active);
    e.mem.set_u16(this + 8, vertices);
    e.mem.set_u32(this + 0x70, node);
    (this, node)
}

/// A stream for the real `GetObjectFromLinkID` (`00a63430`, native in the same family, so no
/// double): every link id it hands out is 0, and object 0 is `linked`.
fn linked_stream(e: &mut Engine, linked: u32) -> u32 {
    let stream = e.mem.alloc(0x5c4);
    let ids = e.mem.alloc(0x20);
    e.mem.set_u32(stream + 0x254, ids);
    e.mem.set_u32(stream + 0x258, 8);
    e.mem.set_u32(stream + 0x25c, 8);
    let objects = e.mem.alloc(8);
    e.mem.set_u32(objects, linked);
    e.mem.set_u32(stream + 0x1f0, objects);
    stream
}

/// Room in a stream's link id set for the real `ReadLinkID` (`00a645b0`, native in the same family,
/// so no double): it reads the id from the stream and adds it there.
fn link_id_room(e: &mut Engine, stream: u32) {
    let ids = e.mem.alloc(0x40);
    e.mem.set_u32(stream + 0x254, ids);
    e.mem.set_u32(stream + 0x258, 0x10);
    e.mem.set_u32(stream + 0x25c, 0);
}

#[test]
fn particle_meshes_data_get_rtti() {
    Diff::new(entry!(
        0x00a9_8b00,
        particle_meshes_data::get_rtti() -> Ptr
    ))
    .family(&NIMAIN)
    .run()
    .assert_same();
}

#[test]
fn particle_meshes_data_load_binary() {
    Diff::new(entry!(
        0x00a9_8a10,
        particle_meshes_data::load_binary(Ptr<particle_meshes_data::NiParticleMeshesData>, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[0x00a6_7ea0])
    .control_words(&[MAIN_THREAD])
    .setup(|e, _| {
        e.register(GEOMETRY_DATA_LOAD, |_, _| Ret::default());
        e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0].max(4)).into_ret());
        e.register(READ_FLOATS, |_, _| Ret::default());
        e.register(MEMSET, |_, _| Ret::default());
        e.register(MEMORY_DEALLOCATE, |_, _| Ret::default());
        let (this, _) = data(e, 0, 0);
        let stream = e.mem.alloc(0x260);
        let input = e.mem.alloc(0x10);
        e.mem.set_u32(stream + 0x24c, input);
        link_id_room(e, stream);
        e.mem.set_u32(input + 8, 0x00ff_2a00);
        e.register(0x00ff_2a00, |e, a| {
            for i in 0..a[2] {
                e.mem.set_u8(a[1] + i, 0);
            }
            a[2].into_ret()
        });
        vec![this, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn particle_meshes_data_save_binary() {
    Diff::new(entry!(
        0x00a9_8ab0,
        particle_meshes_data::save_binary(Ptr<particle_meshes_data::NiParticleMeshesData>, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[0x00a6_8520])
    .control_words(&[MAIN_THREAD])
    .setup(|e, _| {
        e.register(GEOMETRY_DATA_SAVE, |_, _| Ret::default());
        let (this, _) = data(e, 0, 0);
        let stream = e.mem.alloc(0x260);
        let output = e.mem.alloc(0x10);
        e.mem.set_u32(stream + 0x250, output);
        e.mem.set_u32(output + 0xc, 0x00ff_2b00);
        e.register(0x00ff_2b00, |_, a| a[2].into_ret());
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(stream, vtable);
        e.mem.set_u32(vtable + 0x30, 0x0330_0030);
        vec![this, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn particle_meshes_data_set_active_vertex_count() {
    Diff::new(entry!(
        0x00a9_8a30,
        particle_meshes_data::set_active_vertex_count(
            Ptr<particle_meshes_data::NiParticleMeshesData>,
            u16,
        )
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 2, 5, 8, 9, 0xffff])])
    .setup(|e, c| {
        let (this, _) = data(e, 5, 8);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn particle_meshes_data_register_streamables() {
    Diff::new(entry!(
        0x00a9_8a80,
        particle_meshes_data::register_streamables(
            Ptr<particle_meshes_data::NiParticleMeshesData>,
            Ptr,
        ) -> bool
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        object_world(e);
        let answer = c.word(0);
        let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        e.register_double(FAKE_STREAM_REG_OBJ, move |_, _| answer.into_ret());
        let (this, _) = data(e, 0, 0);
        vec![this, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn particle_meshes_data_is_equal() {
    Diff::new(entry!(
        0x00a9_8ad0,
        particle_meshes_data::is_equal(
            Ptr<particle_meshes_data::NiParticleMeshesData>,
            Ptr,
        ) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[BOUNDS_DIFFER])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, c| {
        object_world(e);
        let base = c.word(0);
        let nodes = c.word(1);
        let rtti = make_rtti(e, b"NiParticleMeshesData", 0);
        e.register_double(FAKE_RTTI, move |_, _| rtti.into_ret());
        e.register_double(BOUNDS_DIFFER, move |_, _| u32::from(base == 0).into_ret());
        let vt = e.mem.alloc(0x20);
        e.mem.set_u32(vt + 8, FAKE_RTTI);
        let (this, _) = data(e, 0, 0);
        let (other, _) = data(e, 0, 0);
        e.mem.set_u32(this, vt);
        e.mem.set_u32(other, vt);
        if nodes == 0 {
            e.register(0x0330_005c, |_, _| 0x100u32.into_ret());
        }
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn particle_meshes_data_constructor() {
    Diff::new(entry!(
        0x00a9_8b10,
        particle_meshes_data::constructor(
            Ptr<particle_meshes_data::NiParticleMeshesData>,
        )
            -> Ptr<particle_meshes_data::NiParticleMeshesData>
    ))
    .family(&NIMAIN)
    .goes_by_address(&[0x00a5_ecb0, 0x00aa_13e0])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        counting(e);
        if c.word(0) == 1 {
            e.register(ALLOCATE, |e, a| e.mem.alloc(a[0]).into_ret());
            e.register(NODE_CONSTRUCTOR, |_, a| a[0].into_ret());
        } else {
            e.register(ALLOCATE, |_, _| 0u32.into_ret());
        }
        let this = e.mem.alloc(0x78);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn particle_meshes_data_destructor_body() {
    Diff::new(entry!(
        0x00a9_8b90,
        particle_meshes_data::destructor_body(
            Ptr<particle_meshes_data::NiParticleMeshesData>,
        ) -> u32
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        counting(e);
        e.register(PARTICLES_DATA_DESTRUCTOR, |_, _| 0x99u32.into_ret());
        let (this, node) = data(e, 0, 0);
        if c.word(0) == 0 {
            e.mem.set_u32(this + 0x70, 0);
        }
        let vtable = e.mem.u32(node);
        e.mem.set_u32(vtable + 4, 0x0330_0004);
        vec![this]
    })
    .goes_by_address(&[0x00a9_6800])
    .run()
    .assert_same();
}

#[test]
fn particle_meshes_data_remove_particle() {
    Diff::new(entry!(
        0x00a9_8bf0,
        particle_meshes_data::remove_particle(Ptr<particle_meshes_data::NiParticleMeshesData>, u32)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[0x00a9_64c0])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[3, 0xab_0003, 0x1_0001, 0])])
    .setup(|e, c| {
        counting(e);
        e.register(PARTICLES_DATA_REMOVE, |_, _| Ret::default());
        let (this, _) = data(e, 4, 8);
        let mesh = e.mem.alloc(0x20);
        let mesh_vtable = e.mem.alloc(0x20);
        e.mem.set_u32(mesh, mesh_vtable);
        e.mem.set_u32(mesh_vtable + 4, 0x0330_0104);
        e.register(0x0330_0104, |_, _| Ret::default());
        e.mem.set_u32(mesh + 4, 1);
        e.register_double(0x0330_00ec, move |e, a| {
            e.mem.set_u32(a[2], mesh);
            Ret::default()
        });
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn particle_meshes_data_meshes_update() {
    Diff::new(entry!(
        0x00a9_8c90,
        particle_meshes_data::meshes_update(Ptr<particle_meshes_data::NiParticleMeshesData>)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[0x004f_0180])
    .control_words(&[MAIN_THREAD, OTHER_THREADS])
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2]), Input::F32, Input::F32])
    .setup(|e, c| {
        e.register(QUATERNION_TO_ROTATION, |_, _| Ret::default());
        let (this, node) = data(e, 2, 2);
        let children = e.mem.alloc(8);
        let mesh = e.mem.alloc(0x68);
        if c.word(0) >= 1 {
            e.mem.set_u32(children + 4, mesh);
        }
        e.mem.set_u32(node + 0xa0, children);
        let vertices = e.mem.alloc(24);
        for i in 0..6 {
            e.mem.set_u32(vertices + 4 * i, 0x3f80_0000 + i);
        }
        e.mem.set_u32(this + 0x20, vertices);
        let sizes = e.mem.alloc(8);
        e.mem.set_u32(sizes + 4, c.f32(1).to_bits());
        e.mem.set_u32(this + 0x54, sizes);
        let radii = e.mem.alloc(8);
        e.mem.set_u32(radii + 4, c.f32(2).to_bits());
        e.mem.set_u32(this + 0x4c, radii);
        if c.word(0) == 2 {
            let rotations = e.mem.alloc(32);
            e.mem.set_u32(this + 0x58, rotations);
        }
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn particle_meshes_data_create() {
    Diff::new(entry!(
        0x00a9_8d30,
        particle_meshes_data::create() -> Ptr<particle_meshes_data::NiParticleMeshesData>
    ))
    .family(&NIMAIN)
    .goes_by_address(&[0x00a5_ecb0, 0x00aa_13e0])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .expect_stops(|c| c.word(0) == 0)
    .setup(|e, c| {
        counting(e);
        e.register(NODE_CONSTRUCTOR, |_, a| a[0].into_ret());
        if c.word(0) == 1 {
            e.register(ALLOCATE, |e, a| e.mem.alloc(a[0]).into_ret());
        } else {
            e.register(ALLOCATE, |_, _| 0u32.into_ret());
        }
        vec![]
    })
    .run()
    .assert_same();
}

#[test]
fn particle_meshes_data_link_object() {
    Diff::new(entry!(
        0x00a9_8d60,
        particle_meshes_data::link_object(Ptr<particle_meshes_data::NiParticleMeshesData>, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NOTHING_STUB])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        object_world(e);
        counting(e);
        let linked = if c.word(0) == 1 {
            let linked = e.mem.alloc(0x20);
            e.mem.set_u32(linked + 4, 2);
            linked
        } else {
            0
        };
        let (this, _) = data(e, 0, 0);
        let stream = linked_stream(e, linked);
        vec![this, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn particle_meshes_data_scalar_deleting_destructor() {
    Diff::new(entry!(
        0x00a9_8dc0,
        particle_meshes_data::scalar_deleting_destructor(
            Ptr<particle_meshes_data::NiParticleMeshesData>,
            u32,
        ) -> Ptr<
            particle_meshes_data::NiParticleMeshesData,
        >
    ))
    .family(&NIMAIN)
    .goes_by_address(&[0x00aa_1460])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        counting(e);
        e.register(PARTICLES_DATA_DESTRUCTOR, |_, _| 0x99u32.into_ret());
        e.register(SIZED_DELETE, |_, _| Ret::default());
        let (this, _) = data(e, 0, 0);
        let flags = c.word(0);
        vec![this, flags]
    })
    .goes_by_address(&[0x00a9_6800])
    .run()
    .assert_same();
}

#[test]
fn particle_meshes_data_get_viewer_strings() {
    Diff::new(entry!(
        0x00a9_8de0,
        particle_meshes_data::get_viewer_strings(
            Ptr<particle_meshes_data::NiParticleMeshesData>,
            Ptr,
        )
    ))
    .family(&NIMAIN)
    .goes_by_address(&[0x0096_ae90, 0x00aa_1070])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        object_world(e);
        all_viewer_doubles(e);
        e.mem.set_u32(RTTI, 0x0109_d000);
        e.mem.set_u32(0x011f_5f64, 0x0109_d100);
        e.register(ARRAY_SET_SIZE, |_, _| Ret::default());
        e.register(ARRAY_SET_AT, |_, _| Ret::default());
        let strings = e.mem.alloc(0x10);
        let (capacity, size) = match c.word(0) {
            0 => (1u16, 0u16),
            1 => (1, 1),
            _ => (0, 0),
        };
        e.mem.set_u16(strings + 8, capacity);
        e.mem.set_u16(strings + 0xa, size);
        e.mem.set_u16(strings + 0xe, 3);
        let this = e.mem.alloc(0x78);
        vec![this, strings]
    })
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
}
