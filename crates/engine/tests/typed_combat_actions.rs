//! Action allocation, precondition indexing and release of populated and sparse tables.
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::ai::combat_actions;

const ACTIONS: u32 = 0x011f_1420;
const LISTS: u32 = 0x011f_13d0;
const CTORS: &[u32] = &[
    0x0097_b0b0,
    0x0097_b280,
    0x0097_ad10,
    0x0097_aeb0,
    0x0097_b620,
    0x0097_b7a0,
    0x0097_b9e0,
    0x0097_b350,
    0x0097_b4e0,
    0x0097_bbd0,
    0x0097_bfe0,
    0x0097_c170,
    0x0097_c3a0,
    0x0097_c560,
    0x0097_c700,
    0x0097_c850,
    0x0097_c9d0,
    0x0097_ca60,
    0x0097_cb70,
    0x0097_cc00,
    0x0097_cc80,
    0x0097_cd30,
    0x0097_ce90,
    0x0097_cfe0,
    0x0097_d1c0,
    0x0097_d250,
    0x0097_d130,
];

#[test]
fn create_action() {
    Diff::new(entry!(0x0097_9f90,combat_actions::create_action(u32)->Ptr))
        .goes_by_address(CTORS)
        .goes_by_address(&[0x0040_1000, 0x005b_5e40])
        .inputs(&[
            Input::Of(&[
                0,
                1,
                2,
                3,
                4,
                5,
                6,
                7,
                8,
                9,
                10,
                11,
                12,
                13,
                14,
                15,
                16,
                17,
                18,
                19,
                20,
                21,
                22,
                23,
                24,
                25,
                26,
                27,
                u32::MAX,
            ]),
            Input::Flag,
        ])
        .setup(|e, c| {
            let fail = c.word(1) != 0;
            e.register_double(0x0040_1000, move |e, a| {
                ret(if fail { 0 } else { e.mem.alloc(a[0]) })
            });
            e.register_double(0x005b_5e40, |_, _| ret(0));
            for &ctor in CTORS {
                e.register_double(ctor, |e, a| {
                    e.mem.set_u32(a[0], a[1]);
                    ret(a[0] + 4)
                });
            }
            vec![c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn initialize_actions() {
    Diff::new(entry!(0x0097_a990, combat_actions::initialize_actions()))
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(&[0x0040_3d30, 0x0097_9f90, 0x007d_6bb0, 0x0097_ab30])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            e.map(0x011f_1000, 0x1000);
            let mode = c.word(0);
            e.register_double(0x0097_9f90, move |e, a| {
                if mode == 0 || a[0] % 3 == 1 {
                    return ret(0);
                }
                let block = e.mem.alloc(0x2c);
                if mode >= 2 {
                    let entry = e.mem.alloc(4);
                    e.mem.set_u32(entry, a[0] % 20);
                    e.mem.set_u32(block + 0x14, entry);
                    if mode == 3 {
                        let next = e.mem.alloc(8);
                        e.mem.set_u32(next, entry);
                        e.mem.set_u32(block + 0x18, next);
                    }
                }
                ret(block)
            });
            e.register_double(0x007d_6bb0, |_, a| ret(a[0] + 0x14));
            e.register_double(0x0062_d990, |e, a| ret(e.mem.u32(a[0] + 4)));
            e.register_double(0x0097_ab30, |e, a| {
                e.mem.set_u32(LISTS + a[0] * 4, a[1]);
                ret(0)
            });
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn release_actions() {
    Diff::new(entry!(0x0097_aa40, combat_actions::release_actions()))
        .goes_by_address(&[0x0097_ab00, 0x0047_0470, 0x0047_02f0])
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            e.map(0x011f_1000, 0x1000);
            let mode = c.word(0);
            if mode != 0 {
                for i in [0, 5, 26] {
                    e.set_global(ACTIONS + i * 4, 0x4000u32 + i * 4);
                }
                for i in [0, 7, 19] {
                    e.set_global(LISTS + i * 4, 0x5000u32 + i * 4);
                }
            }
            e.register_double(0x0097_ab00, |_, _| ret(0));
            e.register_double(0x0047_0470, move |e, a| {
                if mode == 2 {
                    e.set_global(LISTS + (a[0] - 0x5000), 0u32);
                }
                ret(0)
            });
            e.register_double(0x0047_02f0, |_, _| ret(0));
            vec![]
        })
        .run()
        .assert_same();
}
fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}
