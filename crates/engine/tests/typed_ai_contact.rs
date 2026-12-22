//! The differential test of the projectile's contact listener and the VATS object of the AI
//! family (`engine_typed::ai::run_009c6490`) against their translations: the listener's report,
//! its script action flags, its collision-box ray, the collidable's reference, the thunk, the
//! constructor and the destructor.
//!
//! The world of each test: the objects with their vtables, the doubles of the callees (plain
//! answers that write what the code reads back), and the exe's constants mapped.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::ai::{run_009c6490, AI};

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn stub(e: &mut Engine, addrs: &[u32]) {
    for addr in addrs {
        e.register(*addr, |_, _| Ret::default());
    }
}

#[test]
fn context_destructor_adjusts_the_controller_pointer() {
    const CONTEXT: u32 = 0x3e0;
    const DESTROY_CONTROLLER: u32 = 0x00c7_05c0;
    const RELEASE: u32 = 0x0055_3380;
    Diff::new(entry!(0x009c_6a20, run_009c6490::forward_deleting_destructor(Ptr, u32) -> u32))
        .family_with_doubles(&AI)
        .goes_by_address(&[DESTROY_CONTROLLER])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            let this = e.mem.alloc(0x654);
            e.register_double(DESTROY_CONTROLLER, move |_, a| {
                assert_eq!(a[0], this);
                Ret::default()
            });
            e.register_double(RELEASE, move |_, a| {
                assert_eq!(a[0], this);
                Ret::default()
            });
            vec![this + CONTEXT, case.word(0)]
        })
        .goes_by_address(&[0x0055_3380])
        .run()
        .assert_same();
}

#[test]
fn vats_object_construct() {
    const MEMBER_CONSTRUCTOR_A: u32 = 0x0063_3c90;
    const MEMBER_CONSTRUCTOR_B: u32 = 0x0066_b0d0;
    const CLEARED_GLOBAL: u32 = 0x011f_21b8;
    Diff::new(entry!(0x009c_6a30, run_009c6490::construct(Ptr) -> Ptr))
        .family_with_doubles(&AI)
        .goes_by_address(&[0x0063_3c90, 0x0066_b0d0])
        .setup(|e, _| {
            e.map(CLEARED_GLOBAL & !0xfff, 0x1000);
            e.mem.set_u32(CLEARED_GLOBAL, 0x55);
            stub(e, &[MEMBER_CONSTRUCTOR_A, MEMBER_CONSTRUCTOR_B]);
            let this = e.mem.alloc(0x50);
            for i in 0..0x13u32 {
                e.mem.set_u32(this + i * 4, 0xffff_ffff);
            }
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn vats_object_destruct() {
    const CLEAR_DATA: u32 = 0x009c_6ba0;
    const MEMBER_DESTRUCTOR: u32 = 0x0045_cec0;
    const BASE_DESTRUCTOR: u32 = 0x0046_ffb0;
    Diff::new(entry!(0x009c_6b30, run_009c6490::destruct(Ptr)))
        .family_with_doubles(&AI)
        .goes_by_address(&[0x0045_cec0, 0x0046_ffb0])
        .setup(|e, _| {
            stub(e, &[CLEAR_DATA, MEMBER_DESTRUCTOR, BASE_DESTRUCTOR]);
            vec![e.mem.alloc(0x40)]
        })
        .run()
        .assert_same();
}

#[test]
fn reference_of_collidable() {
    const GET_NI_AV_OBJECT: u32 = 0x00c7_fa90;
    const FIND_REFERENCE_FOR_3D: u32 = 0x0056_f930;
    Diff::new(entry!(0x009c_69e0, run_009c6490::reference_of_collidable(u32) -> u32))
        .family_with_doubles(&AI)
        .goes_by_address(&[0x0056_f930, 0x00c7_fa90])
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.register(GET_NI_AV_OBJECT, |e, a| ret(e.mem.u32(a[0])));
            e.register(FIND_REFERENCE_FOR_3D, |_, a| ret(a[0] + 1));
            let collidable = e.mem.alloc(4);
            e.mem.set_u32(collidable, case.word(0) * 0x5000);
            vec![collidable]
        })
        .run()
        .assert_same();
}

// ---- The contact listener ---------------------------------------------------------------------

const GET_NI_AV_OBJECT: u32 = 0x00c7_fa90;
const FIND_REFERENCE_FOR_3D: u32 = 0x0056_f930;
const CONTACT_CALLS: &[u32] = &[
    SELF_GETTER,
    HIT_COUNT,
    0x009c_69e0,
    0x004b_5950,
    0x004b_5a80,
];
const SELF_GETTER: u32 = 0x0068_15c0;
const MEMBER_AT_10: u32 = 0x0046_0140;
const COLLIDABLE_OBJECT: u32 = 0x004b_5950;
const OBJECT_BODY: u32 = 0x004b_5a80;
const LAYER_SOURCE: u32 = 0x0043_b4f0;
const LAYER: u32 = 0x0043_b4d0;
const EXTRA_LIST: u32 = 0x005d_43c0;
const SCRIPT_OF_PROJECTILE: u32 = 0x0047_6c90;
const IS_KIND_OF: u32 = 0x0043_b300;
const RTTI_COLLISION_BOX: u32 = 0x0126_8444;
const FIND_FIRST_COLLISION_OBJECT: u32 = 0x004b_5260;
const RIGID_BODY: u32 = 0x006f_a820;
const LAYER_TEST: u32 = 0x009c_19e0;
const MATRIX_MULTIPLY: u32 = 0x0043_f8d0;
const GET_LOOKING: u32 = 0x0093_1d70;
const POINT_SCALED: u32 = 0x0045_bb20;
const POINT_ADD: u32 = 0x0043_9e90;
const RAY_CAST: u32 = 0x009c_5ba0;
const RAY_HITS: u32 = 0x008c_dd90;
const HIT_COUNT: u32 = 0x0072_6070;
const HIT_AT: u32 = 0x004a_46b0;
const HIT_COPY: u32 = 0x0069_6c30;
const COPY_POINT: u32 = 0x0045_8620;
const COPY_POINT_MODEL: u32 = 0x004a_3970;
const SET_ACTION_FLAG: u32 = 0x005a_c750;
const RAY_CONSTRUCT: u32 = 0x004a_3c20;
const MATRIX_ROTATION: u32 = 0x004a_0c90;
const MAKE_X_ROTATION: u32 = 0x0052_4ac0;
const MATRIX_COLUMN: u32 = 0x0043_9f50;
const POINT_NORMALIZE: u32 = 0x004a_0c10;
const RAY_SET_START: u32 = 0x004a_3da0;
const RAY_SET_END: u32 = 0x007f_68a0;
const RAY_SET_COLLECTOR: u32 = 0x004a_3fb0;
const COLLECTOR_CONSTRUCT: u32 = 0x004a_3a70;
const COLLECTOR_DESTRUCT: u32 = 0x004a_3bc0;
const RAY_LENGTH: u32 = 0x0101_3974;
const REPORT_SLOT: u32 = 0x732c;

fn doubles(e: &mut Engine) {
    e.register(GET_NI_AV_OBJECT, |e, a| ret(e.mem.u32(a[0])));
    e.register(FIND_REFERENCE_FOR_3D, |e, a| ret(e.mem.u32(a[0] + 0x10)));
    e.register(SELF_GETTER, |_, a| ret(a[0]));
    e.register(MEMBER_AT_10, |_, a| ret(a[0] + 0x10));
    e.register(COLLIDABLE_OBJECT, |e, a| ret(e.mem.u32(a[0])));
    e.register(OBJECT_BODY, |e, a| ret(e.mem.u32(a[0] + 0x14)));
    e.register(LAYER_SOURCE, |_, a| ret(a[0]));
    e.register(LAYER, |e, a| ret(e.mem.u32(a[0] + 0x10)));
    e.register(EXTRA_LIST, |_, a| ret(a[0] + 0x100));
    e.register(SCRIPT_OF_PROJECTILE, |_, _| ret(0x6600));
    e.register(IS_KIND_OF, |e, a| {
        ret(u32::from(e.mem.u32(a[1] + 0x14) == a[0]))
    });
    e.register(FIND_FIRST_COLLISION_OBJECT, |_, _| ret(0x4c00));
    e.register(RIGID_BODY, |e, _| ret(e.mem.u32(0x7e00)));
    e.register(LAYER_TEST, |_, _| ret(1));
    e.register(MATRIX_MULTIPLY, |_, a| ret(a[1]));
    e.register(GET_LOOKING, |_, _| Ret::default());
    e.register(POINT_SCALED, |_, a| ret(a[1]));
    e.register(POINT_ADD, |e, a| {
        e.mem.set_u32(a[1], 0x1234);
        ret(a[1])
    });
    e.register(RAY_CAST, |_, _| ret(1));
    e.register(RAY_HITS, |_, _| ret(0x7e40));
    e.register(HIT_COUNT, |_, _| ret(1));
    e.register(HIT_AT, |_, _| ret(0x7e80));
    e.register(HIT_COPY, |e, a| {
        let bytes = e.mem.bytes(a[1], 0x60);
        e.mem.write(a[0], &bytes);
        Ret::default()
    });
    stub(
        e,
        &[
            COPY_POINT,
            COPY_POINT_MODEL,
            SET_ACTION_FLAG,
            RAY_CONSTRUCT,
            MATRIX_ROTATION,
            MAKE_X_ROTATION,
            MATRIX_COLUMN,
            POINT_NORMALIZE,
            RAY_SET_START,
            RAY_SET_END,
            RAY_SET_COLLECTOR,
            COLLECTOR_CONSTRUCT,
            COLLECTOR_DESTRUCT,
            REPORT_SLOT,
        ],
    );
    e.register(0x71f4, |_, a| ret(a[0] + 0x40));
    e.register(0x72bc, |_, _| Ret::default());
    e.register(0x71d0, |_, _| ret(0x0d00));
    e.map(0x7e00, 0x200);
    e.map(RAY_LENGTH & !0xfff, 0x1000);
    e.mem.set_f32(RAY_LENGTH, 1000.0);
}

fn object(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
    let table = e.mem.alloc(0x400);
    for (slot, target) in slots {
        e.mem.set_u32(table + slot, *target);
    }
    let p = e.mem.alloc(0x200);
    e.mem.set_u32(p, table);
    p
}

struct Contact {
    listener: u32,
    hit: u32,
    body: u32,
}

fn contact(e: &mut Engine) -> Contact {
    let projectile = object(e, &[(0x32c, REPORT_SLOT), (0x1f4, 0x71f4), (0x2bc, 0x72bc)]);
    let listener = e.mem.alloc(0x250);
    e.mem.set_u32(listener + 0x240, projectile);
    let reference = object(e, &[(0x1d0, 0x71d0)]);
    let body = e.mem.alloc(0x20);
    let av = e.mem.alloc(0x20);
    e.mem.set_u32(av + 0x10, reference);
    e.mem.set_u32(av + 0x14, body);
    let collidable = e.mem.alloc(4);
    e.mem.set_u32(collidable, av);
    let hit = e.mem.alloc(0x60);
    e.mem.set_u32(hit + 0x48, collidable);
    e.mem.set_u32(hit + 0x4c, 0x77);
    Contact {
        listener,
        hit,
        body,
    }
}

#[test]
fn contact_listener_reports_the_contact() {
    Diff::new(entry!(
        0x009c_6490,
        run_009c6490::contact_listener(Ptr, u32, u32)
    ))
    .goes_by_address(CONTACT_CALLS)
    .goes_by_address(&[0x0043_b4d0, 0x0043_b4f0, 0x0045_8620, 0x0046_0140])
    .setup(|e, _| {
        doubles(e);
        let c = contact(e);
        vec![c.listener, 0, c.hit]
    })
    .goes_by_address(&[0x004a_3970])
    .run()
    .assert_same();
}

#[test]
fn contact_listener_flags_the_script_on_layer_0x17() {
    Diff::new(entry!(
        0x009c_6490,
        run_009c6490::contact_listener(Ptr, u32, u32)
    ))
    .goes_by_address(CONTACT_CALLS)
    .goes_by_address(&[
        0x0043_b4d0,
        0x0043_b4f0,
        0x0045_8620,
        0x0046_0140,
        0x0047_6c90,
    ])
    .goes_by_address(&[0x005d_43c0])
    .setup(|e, _| {
        doubles(e);
        let c = contact(e);
        e.mem.set_u32(c.body + 0x10, 0x18);
        vec![c.listener, 0, c.hit]
    })
    .goes_by_address(&[0x004a_3970])
    .run()
    .assert_same();
}

#[test]
fn contact_listener_casts_a_ray_for_a_collision_box() {
    Diff::new(entry!(
        0x009c_6490,
        run_009c6490::contact_listener(Ptr, u32, u32)
    ))
    .goes_by_address(CONTACT_CALLS)
    .goes_by_address(&[
        0x0043_9e90,
        0x0043_b4d0,
        0x0043_b4f0,
        0x0045_8620,
        0x0045_bb20,
        0x0046_0140,
        0x004a_0c10,
        0x0069_6c30,
        0x006f_a820,
        0x008c_dd90,
        0x0093_1d70,
        0x009c_19e0,
        0x009c_5ba0,
        0x004b_5260,
    ])
    .goes_by_address(&[
        RAY_SET_END,
        RAY_SET_COLLECTOR,
        0x004a_46b0,
        0x004a_3a70,
        0x004a_3bc0,
    ])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        doubles(e);
        let c = contact(e);
        e.mem.set_u32(c.body + 0x14, RTTI_COLLISION_BOX);
        e.mem.set_u32(0x7e00, 0x6100);
        e.mem.set_f32(0x7e80 + 0x10, 0.25);
        e.mem.set_u32(0x7e80 + 0x50, 0x5550);
        let hit = case.word(0) != 0;
        // The ray's answer for this case: the fixture's 1 or a miss.
        e.register_double(RAY_CAST, move |_, _| ret(u32::from(hit)));
        vec![c.listener, 0, c.hit]
    })
    .goes_by_address(&[0x004a_3970])
    .goes_by_address(&[0x0052_4ac0])
    .goes_by_address(&[0x0043_9f50])
    .goes_by_address(&[0x004a_0c90, 0x004a_3c20, 0x004a_3da0])
    .run()
    .assert_same();
}
