use engine as _;
use engine_core::prelude::*;
use engine_core::typed::{
    diff::{Diff, Input},
    leaf::LEAVES,
};
use engine_typed::forms::object_activation as activation;
const CASES: Input = Input::Of(&[
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22,
]);
const LOCK_CALLS: &[u32] = &[
    0x00ec_43fb,
    0x0056_9160,
    0x0051_7360,
    0x0057_89b0,
    0x0089_1db0,
    0x0040_3df0,
    0x0070_52f0,
    0x0045_3a70,
    0x0048_3710,
    0x00ad_7550,
    0x0040_8da0,
    0x0043_09e0,
    0x0043_0ae0,
    0x0070_6f30,
    0x0070_5830,
    0x0060_0900,
    0x0060_0940,
    0x0060_0920,
    0x0049_8910,
    0x00ad_73b0,
];
fn doubles(e: &mut Engine, calls: &[u32]) {
    for &call in calls {
        e.register_double(call, |_, _| Ret::default());
    }
}
fn object(e: &mut Engine) -> u32 {
    let base = e.mem.alloc(0x610);
    let table = e.mem.alloc(0x618);
    e.mem.set_u32(base, table);
    for slot in [
        0, 0x44, 0x134, 0x17c, 0x1d0, 0x1e4, 0x1f4, 0x214, 0x218, 0x4c8, 0x610,
    ] {
        let callback = 0x00ab_3000 + slot;
        e.mem.set_u32(table + slot, callback);
        e.register_double(callback, |_, _| 1u32.into_ret());
    }
    base
}
fn scenario(e: &mut Engine, mode: u32, calls: &[u32]) -> Vec<u32> {
    doubles(e, LOCK_CALLS);
    doubles(e, calls);
    doubles(
        e,
        &[
            0x0056_91f0,
            0x005e_58f0,
            0x0040_6d00,
            0x0057_3170,
            0x00ad_8830,
            0x00ad_8b60,
            0x0047_a560,
            0x0051_8f00,
            0x0057_5830,
            0x0057_3800,
        ],
    );
    let form = object(e);
    let reference = object(e);
    let actor = object(e);
    let process = object(e);
    let npc = matches!(mode, 7 | 8 | 9 | 10 | 13 | 15 | 17 | 19 | 21);
    let player = if npc { object(e) } else { actor };
    let table = e.mem.u32(form);
    e.mem.set_u32(form + 0x84, table);
    e.mem.set_u32(actor + 0x68, process);
    let lock = e.mem.alloc(16);
    let key = e.mem.alloc(0x40);
    let sound = e.mem.alloc(16);
    e.mem.set_u32(sound + 12, 0x777);
    let data = e.mem.alloc(32);
    e.mem.set_u32(data + 24, 0x7f80_1234);
    for (address, value) in [
        (0x011d_ea3c, player),
        (0x011c_a268, 0x5678),
        (0x011c_92d0, u32::from(mode == 6)),
        (0x011c_9350, u32::from(mode == 6)),
        (0x0101_62c0, 0x7f80_1234),
        (0x0101_6970, 0x7f7f_ffff),
        (0x011d_ea10, 0x4000),
    ] {
        e.map(address, 4);
        e.set_global(address, value);
    }
    if matches!(mode, 4 | 5 | 6 | 8) {
        e.mem.set_u32(lock + 4, key);
    }
    e.mem.set_u32(lock + 12, lock);
    e.register_double(0x00ec_43fb, move |_, _| {
        if mode == 0 { 0 } else { actor }.into_ret()
    });
    e.register_double(0x0056_9160, move |_, _| {
        if (2..=9).contains(&mode) { lock } else { 0 }.into_ret()
    });
    e.register_double(0x0050_21a0, |_, _| true.into_ret());
    e.register_double(0x0056_91f0, move |_, _| lock.into_ret());
    e.register_double(0x0089_1db0, move |_, a| {
        ((a[1] == key && mode != 5) || (a[1] == 0x5678 && mode == 7)).into_ret()
    });
    e.register_double(0x0043_09e0, move |_, _| {
        if mode == 3 { 5u32 } else { 0 }.into_ret()
    });
    e.register_double(0x0043_0ae0, move |_, _| (mode == 5).into_ret());
    e.register_double(0x00ad_7550, |_, a| a[1].into_ret());
    e.register_double(0x00ad_73b0, |_, a| a[1].into_ret());
    e.register_double(0x00ab_34c8, move |_, _| (mode == 22).into_ret());
    e.register_double(0x00ab_31f4, move |_, _| data.into_ret());
    e.register_double(0x0057_85e0, move |_, _| (mode == 9).into_ret());
    e.register_double(0x008c_e390, move |_, _| sound.into_ret());
    e.register_double(0x0056_7790, |_, _| 0x55u32.into_ret());
    e.register_double(0x0047_b250, move |_, _| (mode == 12).into_ret());
    e.register_double(0x0056_8e50, move |e, _| {
        let linked = e.mem.u32(form + 0x100) != 0;
        if mode >= 14 || linked { data } else { 0 }.into_ret()
    });
    e.register_double(0x0051_94d0, move |_, _| matches!(mode, 11..=13).into_ret());
    e.register_double(0x0051_95e0, move |_, _| {
        if mode == 11 { 0u32 } else { 0x980 }.into_ret()
    });
    e.register_double(0x0051_9810, move |e, _| {
        e.mem.set_u32(form + 0x100, u32::from(mode == 13));
        Ret::default()
    });
    e.register_double(0x0094_df60, move |_, _| (mode >= 16).into_ret());
    e.register_double(0x0040_7820, move |_, _| sound.into_ret());
    e.register_double(0x0043_a2b0, |_, _| 0x555u32.into_ret());
    e.register_double(0x0043_a320, |_, _| 0x666u32.into_ret());
    e.register_double(0x0071_7e50, move |_, _| (data + 4).into_ret());
    e.register_double(0x0046_0140, move |_, _| (data + 16).into_ret());
    e.register_double(0x0045_11e0, move |_, _| (mode == 17).into_ret());
    e.register_double(0x0057_5d10, move |_, _| (mode == 18).into_ret());
    vec![
        form,
        reference,
        actor,
        0x1122,
        if mode == 19 { 0 } else { 0x3322 },
        0x5544,
    ]
}
#[test]
fn container_activation_checks_ownership_key_reentry_lockpicking_and_theft() {
    const CALLS: &[u32] = &[
        0x0057_85e0,
        0x008c_e390,
        0x0047_b250,
        0x0056_7790,
        0x008b_fa40,
    ];
    Diff::new(entry!(0x0051_6dc0,activation::activate_container(Ptr,Ptr,Ptr,u32,u32,u32)->bool))
        .family(&LEAVES)
        .goes_by_address(LOCK_CALLS)
        .goes_by_address(CALLS)
        .inputs(&[CASES])
        .setup(|e, c| scenario(e, c.word(0), CALLS))
        .goes_by_address(&[
            0x0047_a560,
            0x0050_21a0,
            0x0056_91f0,
            0x0057_3170,
            0x00ad_8830,
        ])
        .run()
        .assert_same();
}
#[test]
fn door_activation_handles_locked_random_faded_and_immediate_travel() {
    const CALLS: &[u32] = &[
        0x0047_7ba0,
        0x0056_8e50,
        0x0051_94d0,
        0x0051_95e0,
        0x0051_9810,
        0x0094_df60,
        0x0040_7820,
        0x0041_a250,
        0x0041_8900,
        0x005b_b4d0,
        0x00ad_7740,
        0x008f_e960,
        0x0043_a2b0,
        0x0043_a320,
        0x0057_5d10,
        0x0096_2880,
        0x0051_8b70,
        0x0045_11e0,
        0x0046_0140,
        0x0057_57d0,
        0x0057_5770,
        0x008a_e640,
    ];
    Diff::new(entry!(0x0051_80b0,activation::activate_door(Ptr,Ptr,Ptr,u32,u32,u32)->bool))
        .family(&LEAVES)
        .goes_by_address(LOCK_CALLS)
        .goes_by_address(CALLS)
        .inputs(&[CASES])
        .setup(|e, c| scenario(e, c.word(0), CALLS))
        .goes_by_address(&[
            0x0047_a560,
            0x0050_21a0,
            0x0056_91f0,
            0x0057_3170,
            0x0057_3800,
            0x0057_5830,
            0x0071_7e50,
            0x00ad_8830,
        ])
        .run()
        .assert_same();
}
