//! The differential test of the projectile class's constructor, destructor and node update of
//! the AI family (`engine_typed::ai::run_009b7a20`) against their translations: the deleting
//! destructor, both constructors, the destructor with the flag test and the node entry it
//! hands over, the nine-flag set-up (its JIP seam included), the node update and the global key
//! getter.
//!
//! The world of each test: an object with its vtable, the doubles of the callees (plain
//! answers that write what the code reads back), the exe's globals mapped, and thread-local
//! answers for the node's slots.

#[path = "typed_ai_projectile/world.rs"]
pub mod projectile_world;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::ai::{run_009b7a20, AI};
use projectile_world::Common;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn st0(value: f64) -> Ret {
    Ret {
        st0: value,
        ..Ret::default()
    }
}

fn stub(e: &mut Engine, addrs: &[u32]) {
    for addr in addrs {
        e.register(*addr, |_, _| Ret::default());
    }
}

#[test]
fn deleting_destructor() {
    const OPERATOR_DELETE: u32 = 0x0040_1030;
    const BASE_OBJECT: u32 = 0x004181e0;
    const GET_NODE: u32 = 0x0043fcd0;
    const HAS_FLAG: u32 = 0x004fd420;
    Diff::new(entry!(
        0x009b_7a20,
        run_009b7a20::deleting_destructor(Ptr, u32) -> Ptr
    ))
    .with_projectile()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        let this = projectile_world::subclass(e);
        stub(e, &[OPERATOR_DELETE, BASE_OBJECT, GET_NODE, HAS_FLAG]);
        vec![this, case.word(0)]
    })
    .goes_by_address(&[0x00aa_6060, 0x00aa_62e0])
    .goes_by_address(&[0x0055_a430])
    .run()
    .assert_same();
}

#[test]
fn construct_with() {
    const SET_KIND: u32 = 0x004f_15a0;
    Diff::new(entry!(
        0x009b_7af0,
        run_009b7a20::construct_with(Ptr, u32, u32, u32, u32, u32, u32, f32, f32) -> Ptr
    ))
    .with_projectile()
    .goes_by_address(&[0x0055_a2f0])
    .inputs(&[Input::F32, Input::F32])
    .setup(|e, case| {
        let this = projectile_world::subclass(e);
        stub(e, &[SET_KIND]);
        e.mem.set_u8(this + 0x154, 9);
        e.mem.set_u32(this + 0x158, 0xffff_ffff);
        projectile_world::launch(e, this, case.f32(0), case.f32(1))
    })
    .run()
    .assert_same();
}

#[test]
fn construct() {
    const SET_KIND: u32 = 0x004f_15a0;
    Diff::new(entry!(0x009b_7a50, run_009b7a20::construct(Ptr, u8) -> Ptr))
        .with_projectile()
        .goes_by_address(&[0x0055_a2f0])
        .inputs(&[Input::Of(&[0, 1, 0x301])])
        .setup(|e, case| {
            let this = projectile_world::subclass(e);
            stub(e, &[SET_KIND]);
            e.mem.write(this + 0x150, &[0xcd; 0x10]);
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn destruct() {
    const BASE_OBJECT: u32 = 0x004181e0;
    const GET_NODE: u32 = 0x0043fcd0;
    Diff::new(entry!(0x009b_7bc0, run_009b7a20::destruct(Ptr)))
        .with_projectile()
        .inputs(&[Input::Of(&[0, 0x101])])
        .setup(|e, case| {
            let this = projectile_world::subclass(e);
            let flag = case.word(0);
            let base = projectile_world::object(e, 0x100);
            e.register_double(BASE_OBJECT, move |_, _| ret(base));
            e.register_double(0x004f_d420, move |_, _| ret(flag));
            e.register(GET_NODE, |_, _| ret(0x7000));

            e.put_vtable(0x7300, &[0; 0x40]);
            e.mem.set_u32(0x7000, 0x7300);
            e.mem.set_u32(0x7300 + 0x9c, 0x7100);
            e.mem.set_u32(0x7300 + 0xc, 0x7200);
            // The entry the node gives back; its owner (word +0x18) is read by the AI
            // family's native at 009611e0.
            let entry = e.mem.alloc(0x20);
            e.mem.set_u32(entry + 0x18, 0x0800);
            e.register_double(0x7100, move |_, _| ret(entry));
            e.map(0x0800, 0x10);
            e.mem.set_u32(0x0800, 0x7000);
            e.mem.set_u32(0x7000 + 0xe8, 0x7200);
            e.register(0x7200, |_, _| Ret::default());
            e.mem.set_u32(0x011c_6278, 0x66);
            vec![this]
        })
        .goes_by_address(&[0x00aa_6060, 0x00aa_62e0])
        .goes_by_address(&[0x0055_a430])
        .run()
        .assert_same();
}

#[test]
fn flag_test() {
    const HAS_FLAG: u32 = 0x004fd420;
    Diff::new(entry!(0x009b_7c90, run_009b7a20::flag_test(Ptr) -> u32))
        .family(&AI)
        .goes_by_address(&[0x004f_d420])
        .inputs(&[Input::Of(&[0x5000, 0x6000])])
        .setup(|e, case| {
            e.register(HAS_FLAG, |_, a| ret(a[0] + a[1]));
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

fn flag_values(state: u32, first: u32, second: u32, amount: f64) -> Vec<(u32, u32)> {
    let mut e = Engine::new();
    e.map(0x0101_2060 & !0xfff, 0x1000);
    e.register_double(0x0044_ddc0, move |_, _| ret(state));
    e.register(0x0041_81e0, |_, _| ret(0x5000));
    e.register_double(0x004f_df60, move |_, _| ret(first));
    e.register_double(0x009a_7f80, move |_, _| ret(second));
    e.register_double(0x0096_6980, move |_, _| st0(amount));
    e.register(0x005d_e0a0, |_, _| Ret::default());
    e.register(0x009b_da10, |_, _| Ret::default());
    e.call_log = Some(vec![]);
    e.call(0x009b_7cc0, &args![0x7000u32]);
    let log = e.call_log.take().unwrap();
    log.into_iter()
        .filter(|(a, _)| *a == 0x005d_e0a0)
        .map(|(_, w)| (w[1], w[2]))
        .collect()
}

#[test]
fn set_nine_flags() {
    assert_eq!(
        flag_values(0, 2, 1, 1.0),
        vec![
            (0x10, 1),
            (1, 1),
            (8, 1),
            (0x20, 1),
            (2, 0),
            (0x40, 0),
            (0x100, 1),
            (0x8000, 0),
            (0x2000, 1),
        ]
    );
    // State 4: the second test is not asked and counts as 0.
    assert_eq!(
        flag_values(4, 0, 1, 1.0),
        vec![
            (0x10, 0),
            (1, 0),
            (8, 0),
            (0x20, 0),
            (2, 0),
            (0x40, 1),
            (0x100, 1),
            (0x8000, 1),
            (0x2000, 0),
        ]
    );
    // A zero or NaN amount does not count as positive.
    assert_eq!(flag_values(4, 0, 0, 0.0)[5], (0x40, 0));
    assert_eq!(flag_values(4, 0, 0, f64::NAN)[5], (0x40, 0));
    // Only the low byte of the tests counts.
    assert_eq!(flag_values(0, 0x100, 0x200, 1.0)[3], (0x20, 0));
}

#[test]
fn set_nine_flags_diff() {
    const STATE_OWNER: u32 = 0x011f_2250;
    Diff::new(entry!(0x009b_7cc0, run_009b7a20::set_nine_flags(Ptr)))
        .with_projectile()
        .inputs(&[Input::Of(&[0, 4])])
        .setup(|e, case| {
            let this = projectile_world::subclass(e);
            // The full circle a heading is brought below.
            e.map(0x0120_3000, 0x1000);
            e.mem.set_f32(0x0120_31cc, std::f32::consts::TAU);
            e.mem.set_u32(STATE_OWNER + 8, case.word(0));
            const AMOUNT: u32 = 0x64;
            let base = e.mem.alloc(0x100);
            e.mem.set_f32(base + AMOUNT, 1.0);
            e.register_double(0x0041_81e0, move |_, _| ret(base));
            e.register(0x004f_d420, |_, _| ret(1));
            e.register(0x004f_df60, |_, _| ret(1));

            e.register(0x005d_e0a0, |_, _| Ret::default());

            vec![this]
        })
        .goes_by_address(&[0x00a6_d2d0])
        .goes_by_address(&[
            0x0040_3d30,
            0x0044_b070,
            0x004f_df60,
            0x0050_9890,
            0x0052_8cb0,
            0x0056_8ab0,
            0x0061_cc40,
            0x0064_65f0,
            0x006e_bf60,
            0x006f_74f0,
            0x0086_7510,
            0x0096_a970,
            0x00c5_4550,
        ])
        .run()
        .assert_same();
}

#[test]
fn update_node() {
    const NODE_TEST: u32 = 0x0043b300;
    const NODE_SET: u32 = 0x00450f90;
    const BASE_OBJECT: u32 = 0x004181e0;
    const BASE_AMOUNT: u32 = 0x006a78f0;
    const NODE_CHILD_PRESENT: u32 = 0x0045bc00;
    const TEST_FLAG: u32 = 0x00444d00;
    const NODE_CHILD: u32 = 0x0043b4a0;
    const NODE_TRANSFORM: u32 = 0x0043c490;
    const TRANSFORM_APPLY: u32 = 0x00439ef0;
    const LOCAL_LENGTH: u32 = 0x00457990;
    const BOUND_RADIUS: u32 = 0x0084d030;
    const DIVISOR: u32 = 0x009669c0;
    const SET_SCALED_POINT: u32 = 0x009bf370;
    const SYNC_WITH_REFERENCE: u32 = 0x009bf470;
    const MAKE_UPDATE: u32 = 0x0043d410;
    const LIMIT: u32 = 0x00508070;
    const ELAPSED: u32 = 0x00979260;
    Diff::new(entry!(0x009b_7e40, run_009b7a20::update_node(Ptr)))
        .family(&leaf::LEAVES)
        .goes_by_address(&[
            0x0041_81e0,
            0x0043_9ef0,
            0x0043_b300,
            0x0043_b4a0,
            0x0043_d410,
            0x0045_0f90,
            0x0045_7990,
            0x0045_bc00,
            0x006a_78f0,
            0x0084_d030,
            0x0096_69c0,
            0x009b_f370,
            0x009b_f470,
        ])
        .goes_by_address(&[0x0043_c490, 0x0050_8070, 0x0097_9260])
        .goes_by_address(&[0x0044_4d00])
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            e.map(0x0101_2060 & !0xfff, 0x1000);
            let this = e.mem.alloc(0x200);
            e.put_vtable(0x0150_0000, &[0; 0x80]);
            e.mem.set_u32(this, 0x0150_0000);
            e.mem.set_u32(0x0150_01d0, 0x0150_1000);
            e.register(0x0150_1000, |_, _| ret(0x0150_2000));
            e.map(0x0150_2000, 0x10);
            e.mem.set_u32(0x0150_2000, 0x0150_0000);
            e.mem.set_u32(0x0150_00b8, 0x0150_1100);
            e.register(0x0150_1100, |_, _| Ret::default());
            let choice = case.word(0);
            e.register_double(NODE_TEST, move |_, _| {
                ret(if choice == 0 { 0x100 } else { 1 })
            });
            e.register(NODE_SET, |_, _| Ret::default());
            e.register(BASE_OBJECT, |_, _| ret(0x5000));
            e.register_double(BASE_AMOUNT, move |_, _| {
                st0(if choice == 2 { 0.0 } else { 1.0 })
            });
            e.register(NODE_CHILD_PRESENT, |_, a| ret(a[1] + 1));
            let flag = case.word(0) != 0;
            e.register_double(TEST_FLAG, move |_, _| ret(u32::from(flag)));
            e.register(NODE_CHILD, |_, a| ret(0x6000 + a[1]));
            let bound = e.mem.alloc(0x10);
            for word in 0..4u32 {
                e.mem.set_u32(bound + 4 * word, 0x100 + word);
            }
            e.mem.set_u32(0x0150_2000 + 0x20, bound);
            e.register(NODE_TRANSFORM, |_, _| ret(0x7200));
            e.register(TRANSFORM_APPLY, |_, _| Ret::default());
            e.register(LOCAL_LENGTH, |_, _| Ret {
                st0: 1.5,
                ..Ret::default()
            });
            e.register_double(BOUND_RADIUS, |e, a| {
                assert_eq!(e.mem.u32(a[0] + 0xc), 0x103);
                Ret {
                    st0: 2.0,
                    ..Ret::default()
                }
            });
            e.register(DIVISOR, |_, _| Ret {
                st0: 2.0,
                ..Ret::default()
            });
            e.register(SET_SCALED_POINT, |_, _| Ret::default());
            e.register(SYNC_WITH_REFERENCE, |_, _| Ret::default());
            e.register(MAKE_UPDATE, |_, _| Ret::default());
            e.register(LIMIT, |_, _| Ret {
                st0: 3.0,
                ..Ret::default()
            });
            e.register_double(ELAPSED, move |_, _| Ret {
                st0: if choice == 0 { 2.0 } else { 4.0 },
                ..Ret::default()
            });
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn global_key() {
    const GLOBAL_KEY: u32 = 0x011c_6278;
    Diff::new(entry!(0x009b_7cb0, run_009b7a20::global_key() -> u32))
        .family(&AI)
        .setup(|e, _| {
            e.map(GLOBAL_KEY & !0xfff, 0x1000);
            e.mem.set_u32(GLOBAL_KEY, 0x4321);
            vec![]
        })
        .run()
        .assert_same();
}
