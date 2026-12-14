//! The Havok members of `bhkWorldObject`, `bhkEntity`, `bhkRigidBody` and `bhkCollisionObject`
//! (`0056d250` to `0056d5c0`) against their translations.
//!
//! The world: objects and creation infos filled with `0x6b6b6b6b`, the exe's instance counters and
//! the identity quaternion's page mapped and set from a seed (the counters up to `u32::MAX`, the
//! quaternion the exe's own words or distinct ones), and the memory router's thread slot pointing
//! at a router whose allocator's slot 4 hands out a patterned block. What stands in: `TlsGetValue`,
//! the allocator's slot, the world objects' slot 0x9c (answering a word from a seed), the base
//! classes' constructors (each writes its own mark over the vtable word, as theirs do, so the
//! derived vtable's store shows its order) and destructors, the rigid body's member constructor
//! (its mark at +0x14), the vector copy and the byte store (doing their work) and the
//! sized free.

use super::{nothing, ret, CELL_REFS};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::cell_refs::havok_members;
use engine_typed::{crt, facegen, havok, scene};

/// The exe's globals: the instance counters, the identity quaternion and the memory router's TLS
/// index.
const WORLD_OBJECT_COUNT: u32 = 0x0126_810c;
const RIGID_BODY_COUNT: u32 = 0x0126_81bc;
const ENTITY_COUNT: u32 = 0x0126_81fc;
const IDENTITY_QUATERNION: u32 = 0x010c_71b0;
const ROUTER_INDEX_GLOBAL: u32 = 0x0126_8108;
/// The identity quaternion as the exe's `.rdata` holds it (0, 0, 0, 1.0).
const EXE_QUATERNION: [u32; 4] = [0, 0, 0, 0x3f80_0000];

/// The callees that stand in.
const TLS_GET_VALUE: u32 = 0x00fd_f044;
const COPY_VECTOR4: u32 = 0x004a_3f10;

const WORLD_OBJECT_BASE_NEW: u32 = 0x004b_5120;
const FREE_SIZED: u32 = 0x00aa_1460;
/// Where the stand-in slots are registered: `SLOT_FN + slot`.
const SLOT_FN: u32 = 0x00ff_8000;
/// The world objects' slot 0x9c and the allocator's slot 4.
const SLOT_ADD_TO_WORLD: u32 = 0x9c;
const SLOT_ALLOCATE: u32 = 4;
/// A stand-in object's word its slot 0x9c answers.
const ANSWER: u32 = 0x40;
/// A page of the test's own: the router `TlsGetValue` answers.
const ROUTER: u32 = 0x0302_0000;

/// The seeds, and the words a slot answers (0, 1, a high word whose low byte is 0, one whose low
/// byte is 1).
const SEEDS: &[u32] = &[0, 1, 2, 3];
const ANSWERS: &[u32] = &[0, 1, 0x1234_5600, 0x0000_0101, 0xffff_ffff];
/// The scalar deleting destructors' flags: bit 0 clear and set, with other bits around it.
const FLAGS: &[u32] = &[0, 1, 2, 3, 0xffff_fffe, 0xffff_ffff];

/// A block of `n` bytes of `0x6b6b6b6b`.
fn patterned(e: &mut Engine, n: u32) -> u32 {
    let at = e.mem.alloc(n);
    for i in (0..n).step_by(4) {
        e.mem.set_u32(at + i, 0x6b6b_6b6b);
    }
    at
}

/// A base class's constructor or destructor: its mark over the vtable word.
fn marks<const MARK: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    e.mem.set_u32(a[0], MARK);
    ret(a[0])
}

/// The world of a seed: the stand-ins, the counters (the last seed at `u32::MAX`, so they wrap) and
/// the identity quaternion (the exe's words on seed 0, distinct ones on the others).
fn world(e: &mut Engine, seed: u32) {
    crate::locks::install(e);
    const OBJECT_COUNT: u32 = 0x011f_4400;
    e.map(OBJECT_COUNT, 4);
    e.set_global(OBJECT_COUNT, 7u32);
    super::collision_count(e, seed);
    const WORLD_OBJECT: u32 = 0x0103_0394;
    crate::serializable::install(e, WORLD_OBJECT);
    const ENTITY: u32 = 0x0103_02bc;
    crate::serializable::install(e, ENTITY);
    const RIGID_BODY: u32 = 0x0103_01b4;
    crate::serializable::install(e, RIGID_BODY);
    e.register(0x00c9_05b0, nothing);
    e.map(0x0126_8000, 0x1000);
    e.map(0x010c_7000, 0x1000);
    e.map(ROUTER, 0x1000);
    const SERIALIZABLE_DESTRUCT: u32 = 0x00c8_77b0;
    e.register(SERIALIZABLE_DESTRUCT, nothing);
    for (counter, step) in [
        (WORLD_OBJECT_COUNT, 0),
        (ENTITY_COUNT, 1),
        (RIGID_BODY_COUNT, 2),
    ] {
        let count = if seed == 3 {
            u32::MAX
        } else {
            0x100 * seed + 0x11 + step
        };
        e.mem.set_u32(counter, count);
    }
    for (i, word) in (0..).step_by(4).zip(EXE_QUATERNION) {
        let value = if seed == 0 {
            word
        } else {
            0x5100_0000 + 0x1000 * seed + i
        };
        e.mem.set_u32(IDENTITY_QUATERNION + i, value);
    }
    super::gamebryo_heap(
        e,
        |e, a| {
            let size = e.mem.u32(a[1]);
            ret(patterned(e, size))
        },
        nothing,
    );
    e.register(WORLD_OBJECT_BASE_NEW, marks::<0x004b_5120>);
    e.register(COPY_VECTOR4, |e, a| {
        for i in (0..16).step_by(4) {
            let word = e.mem.u32(a[1] + i);
            e.mem.set_u32(a[0] + i, word);
        }
        ret(a[0])
    });
    e.register(SLOT_FN + SLOT_ADD_TO_WORLD, |e, a| {
        ret(e.mem.u32(a[0] + ANSWER))
    });
}

/// A world object whose slot 0x9c is a stand-in answering `answer`.
fn world_object(e: &mut Engine, answer: u32) -> u32 {
    let vtable = patterned(e, 0x100);
    e.mem
        .set_u32(vtable + SLOT_ADD_TO_WORLD, SLOT_FN + SLOT_ADD_TO_WORLD);
    let object = patterned(e, 0x50);
    e.mem.set_u32(object, vtable);
    e.mem.set_u32(object + ANSWER, answer);
    object
}

pub(super) const RIGID_BODY_POST_INIT: u32 = 0x00ff_81bc;
pub(super) const SHAPE_BOUNDS: u32 = 0x00ff_821c;
const FIXED_MOTION_CONSTRUCT: u32 = 0x00d1_dfa0;
const UFLOAT_ASSIGN: u32 = 0x00ca_9360;
const ADD_REFERENCE: u32 = 0x00c9_0510;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const SHAPE_KEY_LIMIT: u32 = 0x00d2_1960;

// These nested maths paths inline helpers also reached at the water entry's own level.
pub(super) const RIGID_BODY_MATHS: &[u32] = &[0x0056_1730, 0x00ec_6040];

pub(super) fn install_rigid_body_init(e: &mut Engine) {
    e.map(0x0100_0000, 0x0030_0000);
    for (address, bits) in [
        (0x0104_da4c, 0x3400_0000),
        (0x0103_0ff4, 0x3e19_999a),
        (0x0101_3974, 0x447a_0000),
        (0x010c_608c, 0x3ffd_70a4),
        (0x0101_7d00, 0x3a83_126f),
        (0x0104_ffb8, 0xba83_126f),
        (0x0101_1d78, 0),
        (0x0101_2054, 0xbf80_0000),
        (0x0101_6248, 0x3f00_0000),
        (0x0102_31a8, 0x3ecc_cccd),
    ] {
        e.map(address, 4);
        e.mem.set_u32(address, bits);
    }
    for (address, bits) in [
        (0x0101_8a90, 0x3fc9_9999_a000_0000),
        (0x0101_7b70, 0x408f_4000_0000_0000),
        (0x0102_e958, 0x3fff_d70a_4000_0000),
    ] {
        e.map(address, 8);
        e.mem.set_u64(address, bits);
    }
    const SET_OBJECT: u32 = 0x00ff_818c;
    const VTABLE: u32 = 0x0103_01b4;
    for (slot, target) in [(0x8c, SET_OBJECT), (0xbc, RIGID_BODY_POST_INIT)] {
        e.map(VTABLE + slot, 4);
        e.mem.set_u32(VTABLE + slot, target);
    }
    e.register(SET_OBJECT, |e, a| {
        e.mem.set_u32(a[0] + 8, a[1]);
        Ret::default()
    });
    e.register(RIGID_BODY_POST_INIT, nothing);
    const FIXED_MOTION_VTABLE: u32 = 0x010c_6cdc;
    for (vtable, slots) in [
        (
            FIXED_MOTION_VTABLE,
            [
                0x00d1_dec0,
                0x00d1_ded0,
                0x00d1_dee0,
                0x00d1_def0,
                0x00c8_6380,
                0x00d1_e140,
                0x00d1_e150,
            ],
        ),
        (
            0x010c_6d54,
            [
                0x00c8_6330,
                0x00c8_6480,
                0x00d1_e290,
                0x00d1_e320,
                0x00c8_6380,
                0x00c8_64b0,
                0x00c8_64d0,
            ],
        ),
        (
            0x010c_6dc4,
            [
                0x00d1_e670,
                0x00c8_6480,
                0x00d1_e750,
                0x00d1_e810,
                0x00c8_6380,
                0x00c8_64b0,
                0x00c8_64d0,
            ],
        ),
    ] {
        for (slot, address) in [0xc, 0x10, 0x1c, 0x20, 0x2c, 0x40, 0x44]
            .into_iter()
            .zip(slots)
        {
            e.mem.set_u32(vtable + slot, address);
        }
    }
    e.register(FIXED_MOTION_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], FIXED_MOTION_VTABLE);
        e.mem.set_u8(a[0] + 8, 4);
        ret(a[0])
    });
    for address in [UFLOAT_ASSIGN, ADD_REFERENCE, REMOVE_REFERENCE] {
        e.register(address, nothing);
    }
    e.register(SHAPE_KEY_LIMIT, |_, _| ret(0));
    e.register(SHAPE_BOUNDS, |e, a| {
        for (offset, value) in [(0, -1.0f32), (0x10, 1.0f32)] {
            for lane in 0..4 {
                e.mem.set_f32(a[3] + offset + 4 * lane, value);
            }
        }
        Ret::default()
    });
}

fn rigid_body_init_world(e: &mut Engine) {
    install_rigid_body_init(e);
    const PATTERN_SHAPE: u32 = 0x6b6b_6b6b;
    let shape_table = patterned(e, 0x20);
    e.mem.set_u32(shape_table + 0x1c, SHAPE_BOUNDS);
    e.map(PATTERN_SHAPE, 0x20);
    e.mem.set_u32(PATTERN_SHAPE, shape_table);
    let table = patterned(e, 0x20);
    let allocator = patterned(e, 0x10);
    e.mem
        .set_u32(table + SLOT_ALLOCATE, SLOT_FN + SLOT_ALLOCATE);
    e.mem.set_u32(allocator, table);
    e.mem.set_u32(ROUTER + 0x10, allocator);
    e.register(TLS_GET_VALUE, |_, _| ret(ROUTER));
    e.register(SLOT_FN + SLOT_ALLOCATE, |e, a| ret(patterned(e, a[1])));
}

#[test]
fn havok_set_identity_quaternion() {
    Diff::new(entry!(
        0x0056_d250,
        havok_members::set_identity_quaternion(Ptr)
    ))
    .family(&CELL_REFS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(SEEDS)])
    .setup(|e, case| {
        world(e, case.word(0));
        vec![patterned(e, 0x20)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_allocate() {
    // Sizes: below 0x10000, at the half-word's top, one past it, and with high bits that the
    // half-word drops.
    Diff::new(entry!(0x0056_d280, havok_members::havok_allocate(u32) -> u32))
        .family(&CELL_REFS)
        .family(&havok::HAVOK)
        .family(&facegen::FACEGEN)
        .inputs(&[
            Input::Of(SEEDS),
            Input::Of(&[0xe0, 0xffff, 0x1_0000, 0x1234_5678]),
        ])
        .setup(|e, case| {
            world(e, case.word(0));
            let index = 5 + case.word(0);
            e.mem.set_u32(ROUTER_INDEX_GLOBAL, index);
            let vtable = patterned(e, 0x10);
            e.mem
                .set_u32(vtable + SLOT_ALLOCATE, SLOT_FN + SLOT_ALLOCATE);
            let allocator = patterned(e, 0x10);
            e.mem.set_u32(allocator, vtable);
            let router = patterned(e, 0x20);
            e.mem.set_u32(router + 0x10, allocator);
            // The block the allocator hands out: a different one each seed.
            let block = patterned(e, 0x10 * (case.word(0) + 1));
            e.mem.set_u32(router + 0x14, block);
            e.mem.set_u32(router + 0x18, index);
            e.mem.set_u32(ROUTER, router);
            // The router for its index only, and the block it keeps.
            e.register(TLS_GET_VALUE, |e, a| {
                let router = e.mem.u32(ROUTER);
                ret(if e.mem.u32(router + 0x18) == a[0] {
                    router
                } else {
                    0
                })
            });
            e.register(SLOT_FN + SLOT_ALLOCATE, |e, _| {
                let router = e.mem.u32(ROUTER);
                ret(e.mem.u32(router + 0x14))
            });
            vec![case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn havok_world_add() {
    Diff::new(entry!(0x0056_d2c0, havok_members::world_add(Ptr, Ptr) -> u8))
        .family(&CELL_REFS)
        .inputs(&[Input::Of(SEEDS), Input::Flag, Input::Of(ANSWERS)])
        .setup(|e, case| {
            world(e, case.word(0));
            let world = patterned(e, 0x20);
            let object = if case.word(1) == 0 {
                0
            } else {
                world_object(e, case.word(2))
            };
            vec![world, object]
        })
        .run()
        .assert_same();
}

#[test]
fn havok_world_object_force_add() {
    Diff::new(entry!(
        0x0056_d490,
        havok_members::world_object_force_add(Ptr, u32) -> u32
    ))
    .family(&CELL_REFS)
    .inputs(&[Input::Of(SEEDS), Input::Of(ANSWERS)])
    .setup(|e, case| {
        world(e, case.word(0));
        let object = world_object(e, case.word(1));
        vec![object, 0x0700_0000 + case.word(0)]
    })
    .run()
    .assert_same();
}

/// A creation info's setter of a vector: the info and a source vector of distinct words.
fn cinfo_and_vector(e: &mut Engine, seed: u32) -> Vec<u32> {
    world(e, seed);
    let cinfo = patterned(e, 0xe0);
    let vector = e.mem.alloc(0x10);
    for i in (0..16).step_by(4) {
        e.mem.set_u32(vector + i, 0x7100_0000 + 0x100 * seed + i);
    }
    vec![cinfo, vector]
}

#[test]
fn havok_cinfo_set_position() {
    Diff::new(entry!(
        0x0056_d300,
        havok_members::cinfo_set_position(Ptr, Ptr)
    ))
    .family(&CELL_REFS)
    .inputs(&[Input::Of(SEEDS)])
    .setup(|e, case| cinfo_and_vector(e, case.word(0)))
    .run()
    .assert_same();
}

#[test]
fn havok_cinfo_set_rotation() {
    Diff::new(entry!(
        0x0056_d320,
        havok_members::cinfo_set_rotation(Ptr, Ptr)
    ))
    .family(&CELL_REFS)
    .inputs(&[Input::Of(SEEDS)])
    .setup(|e, case| cinfo_and_vector(e, case.word(0)))
    .run()
    .assert_same();
}

#[test]
fn havok_copy_vector4() {
    Diff::new(entry!(0x0056_d340, havok_members::copy_vector4(Ptr, Ptr)))
        .family(&CELL_REFS)
        .inputs(&[Input::Of(SEEDS)])
        .setup(|e, case| cinfo_and_vector(e, case.word(0)))
        .run()
        .assert_same();
}

#[test]
fn havok_cinfo_set_byte_d4() {
    // The callers' 5 and 2, and a word whose high bytes the store drops.
    Diff::new(entry!(
        0x0056_d360,
        havok_members::cinfo_set_byte_d4(Ptr, u32)
    ))
    .family(&CELL_REFS)
    .inputs(&[Input::Of(SEEDS), Input::Of(&[5, 2, 0x1234_5603])])
    .setup(|e, case| {
        world(e, case.word(0));
        vec![patterned(e, 0xe0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_rigid_body_new() {
    Diff::new(entry!(
        0x0056_d380,
        havok_members::rigid_body_new(Ptr, Ptr) -> Ptr
    ))
    .family(&CELL_REFS)
    .family(&havok::HAVOK)
    .family(&crt::CRT)
    .ignore_calls(RIGID_BODY_MATHS)
    .goes_by_address(&[0x0056_0dc0, 0x0056_0e50, 0x00ed_2808])
    .goes_by_address(&[0x004e_e810])
    .goes_by_address(&[0x004b_5120])
    .inputs(&[Input::Of(SEEDS)])
    .setup(|e, case| {
        world(e, case.word(0));
        rigid_body_init_world(e);
        vec![patterned(e, 0x1c), patterned(e, 0xe0)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_entity_new() {
    Diff::new(entry!(0x0056_d410, havok_members::entity_new(Ptr) -> Ptr))
        .family(&CELL_REFS)
        .goes_by_address(&[0x004b_5120])
        .inputs(&[Input::Of(SEEDS)])
        .setup(|e, case| {
            world(e, case.word(0));
            vec![patterned(e, 0x14)]
        })
        .run()
        .assert_same();
}

#[test]
fn havok_world_object_new() {
    Diff::new(entry!(
        0x0056_d440,
        havok_members::world_object_new(Ptr) -> Ptr
    ))
    .family(&CELL_REFS)
    .goes_by_address(&[0x004b_5120])
    .inputs(&[Input::Of(SEEDS)])
    .setup(|e, case| {
        world(e, case.word(0));
        vec![patterned(e, 0x14)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_collision_object_new() {
    Diff::new(entry!(
        0x0056_d580,
        havok_members::collision_object_new(Ptr, Ptr) -> Ptr
    ))
    .family(&CELL_REFS)
    .goes_by_address(&[0x00c6_b950])
    .inputs(&[Input::Of(SEEDS), Input::Of(&[0, 0x0712_3450])])
    .setup(|e, case| {
        world(e, case.word(0));
        let this = patterned(e, 0x14);
        const COLLISION_OBJECT: u32 = 0x1c;
        let scene = if case.word(1) == 0 {
            0
        } else {
            let object = patterned(e, COLLISION_OBJECT + 4);
            e.mem.set_u32(object + COLLISION_OBJECT, this);
            object
        };
        vec![this, scene]
    })
    .run()
    .assert_same();
}

fn deleting_object(e: &mut Engine) -> u32 {
    const HK_OBJECT: u32 = 8;
    const WORLD_OBJECT: u32 = 0x10;
    const ACTIONS: u32 = 0x14;
    const NEXT: u32 = 4;
    let this = patterned(e, 0x1c);
    e.mem.set_u32(this + HK_OBJECT, 0);
    e.mem.set_u32(this + WORLD_OBJECT, 0);
    e.mem.set_u32(this + ACTIONS, 0);
    e.mem.set_u32(this + ACTIONS + NEXT, 0);
    this
}

/// A scalar deleting destructor's Diff: an object of junk and every flag.
trait Deleted {
    fn deleted(self) -> Diff;
}

impl Deleted for Diff {
    fn deleted(self) -> Diff {
        self.family(&CELL_REFS)
            .inputs(&[Input::Of(SEEDS), Input::Of(FLAGS)])
            .setup(|e, case| {
                world(e, case.word(0));
                let this = deleting_object(e);
                const OBJECT: u32 = 8;
                const FRAME: u32 = 0x210;
                let other = if case.word(0) & 1 == 0 {
                    0
                } else {
                    patterned(e, FRAME + 4)
                };
                e.mem.set_u32(this + OBJECT, other);
                vec![this, case.word(1)]
            })
    }
}

#[test]
fn havok_world_object_delete() {
    Diff::new(entry!(
        0x0056_d4c0,
        havok_members::world_object_delete(Ptr, u32) -> Ptr
    ))
    .deleted()
    .goes_by_address(&[0x00aa_1460])
    .goes_by_address(&[0x00c8_5790])
    .run()
    .assert_same();
}

#[test]
fn havok_entity_delete() {
    Diff::new(entry!(
        0x0056_d500,
        havok_members::entity_delete(Ptr, u32) -> Ptr
    ))
    .deleted()
    .goes_by_address(&[0x00aa_1460])
    .goes_by_address(&[0x00c9_d620])
    .run()
    .assert_same();
}

#[test]
fn havok_rigid_body_delete() {
    Diff::new(entry!(
        0x0056_d550,
        havok_members::rigid_body_delete(Ptr, u32) -> Ptr
    ))
    .deleted()
    .goes_by_address(&[0x00aa_1460])
    .goes_by_address(&[0x00c8_e9c0])
    .run()
    .assert_same();
}

#[test]
fn havok_collision_object_delete() {
    Diff::new(entry!(
        0x0056_d5c0,
        havok_members::collision_object_delete(Ptr, u32) -> Ptr
    ))
    .deleted()
    .family(&scene::SCENE)
    .goes_by_address(&[0x00aa_1460])
    .goes_by_address(&[0x00c6_c290])
    .run()
    .assert_same();
}

/// A constant answer, against its translation.
trait ConstantCase {
    fn constant_case(self) -> Diff;
}

impl ConstantCase for Diff {
    fn constant_case(self) -> Diff {
        self.family(&CELL_REFS)
            .setup(|e, _| vec![patterned(e, 0x14)])
    }
}

#[test]
fn havok_world_object_rtti() {
    Diff::new(entry!(0x0056_d480, havok_members::world_object_rtti(Ptr) -> u32))
        .constant_case()
        .run()
        .assert_same();
}

#[test]
fn havok_entity_rtti() {
    Diff::new(entry!(0x0056_d4f0, havok_members::entity_rtti(Ptr) -> u32))
        .constant_case()
        .run()
        .assert_same();
}

#[test]
fn havok_rigid_body_rtti() {
    Diff::new(entry!(0x0056_d530, havok_members::rigid_body_rtti(Ptr) -> u32))
        .constant_case()
        .run()
        .assert_same();
}

#[test]
fn havok_rigid_body_cinfo_size() {
    Diff::new(entry!(0x0056_d540, havok_members::rigid_body_cinfo_size(Ptr) -> u32))
        .constant_case()
        .run()
        .assert_same();
}

#[test]
fn havok_collision_object_rtti() {
    Diff::new(entry!(0x0056_d5b0, havok_members::collision_object_rtti(Ptr) -> u32))
        .constant_case()
        .run()
        .assert_same();
}

/// The `NiRTTI` records and the creation info's size as the exe's `MOV EAX, imm32` has them
/// (`0056d487`, `0056d4f7`, `0056d537`, `0056d547`, `0056d5b7`): the Diff above holds the native
/// side to the translation, this to the exe.
#[test]
fn havok_constant_answers_are_the_exes() {
    let mut e = Engine::new_untyped_for_test();
    let this = Ptr::new(0x6b6b_6b6b);
    assert_eq!(havok_members::world_object_rtti(&mut e, this), 0x0126_8110);
    assert_eq!(havok_members::entity_rtti(&mut e, this), 0x0126_8200);
    assert_eq!(havok_members::rigid_body_rtti(&mut e, this), 0x0126_81c0);
    assert_eq!(havok_members::rigid_body_cinfo_size(&mut e, this), 0xe0);
    assert_eq!(
        havok_members::collision_object_rtti(&mut e, this),
        0x0120_43f8
    );
}

/// The seeds reach both sides of the scalar deleting destructors' flag, and the counters wrap:
/// counted on the Diff's own seeds and flags.
#[test]
fn the_havok_seeds_reach_every_branch() {
    let mut freed = [0u32; 2];
    for &seed in SEEDS {
        for &flags in FLAGS {
            let mut e = Engine::new_untyped_for_test();
            world(&mut e, seed);
            let this = deleting_object(&mut e);
            e.call_log = Some(Vec::new());
            e.call(0x0056_d550, &args![this, flags]);
            let log = e.call_log.take().unwrap_or_default();
            let frees = log.iter().filter(|(a, _)| *a == FREE_SIZED).count();
            freed[frees] += 1;
        }
    }
    assert!(freed.iter().all(|&n| n > 0), "kept and freed: {freed:?}");
    let mut e = Engine::new_untyped_for_test();
    world(&mut e, 3);
    rigid_body_init_world(&mut e);
    let object = patterned(&mut e, 0x1c);
    let cinfo = patterned(&mut e, 0xe0);
    e.call(0x0056_d380, &args![object, cinfo]);
    for counter in [WORLD_OBJECT_COUNT, ENTITY_COUNT, RIGID_BODY_COUNT] {
        assert!(e.mem.u32(counter) < 2, "counter {counter:#x} wrapped");
    }
}
