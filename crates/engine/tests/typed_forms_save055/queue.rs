use engine as _;
use engine_core::{
    prelude::*,
    typed::{
        diff::{Diff, Input},
        leaf::LEAVES,
    },
};
use engine_typed::forms::load_queue;

#[test]
fn post_load_runs_both_passes_places_unattached_actors_and_reloads_worlds() {
    const CALLS: &[u32] = &[
        0x0047_c850,
        0x0045_34f0,
        0x0084_95b0,
        0x0096_a2d0,
        0x0086_1ee0,
        0x00ec_43fb,
        0x008d_6f30,
        0x0057_5d70,
        0x005a_e3d0,
        0x0085_6850,
        0x0089_3340,
        0x0085_5010,
        0x0048_39c0,
        0x0048_4af0,
        0x0054_cfd0,
        0x0057_5830,
        0x0057_5700,
        0x0057_3800,
        0x0047_0470,
        0x005f_36f0,
        0x0045_43c0,
        0x0045_1010,
        0x00c6_6300,
        0x00c6_b540,
        0x0045_9920,
        0x0095_0bb0,
        0x0044_4850,
        0x0045_6520,
        0x0045_1590,
        0x0057_d0a0,
        0x0048_3710,
        0x0040_1030,
        0x0086_3db0,
        0x0046_ffb0,
    ];
    Diff::new(entry!(
        0x0085_8af0,
        load_queue::finish_load(Ptr, Ptr, Ptr, bool)
    ))
    .family(&LEAVES)
    .goes_by_address(CALLS)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, c| {
        let mode = c.word(0);
        let game = e.mem.alloc(64);
        let array = e.mem.alloc(24);
        let slots = e.mem.alloc(12);
        let actor = e.mem.alloc(32);
        let player = e.mem.alloc(32);
        let loc = e.mem.alloc(12);
        let table = e.mem.alloc(512);
        for page in [
            0x011d_e000,
            0x011c_3000,
            0x0120_2000,
            0x011f_4000,
            0x011a_9000,
        ] {
            e.map(page, 4096);
        }
        for (address, value) in [
            (0x011d_ea3c, player),
            (0x011d_ea10, 55),
            (0x011c_3b3c, 23),
            (0x0120_2d98, 44),
            (game, 88),
            (game + 32, if mode == 1 { 0 } else { array }),
            (array + 4, slots),
            (array + 12, 3),
            (loc + 4, 11),
            (loc + 8, 12),
            (player + 4, 0x7fc00001),
            (0x011a_9478, 0x80000000),
            (0x011f_426c, 0x3f800000),
        ] {
            e.mem.set_u32(address, value);
        }
        for p in [array, player, actor] {
            e.mem.set_u32(p, table);
        }
        for offset in [0, 0x68, 0x6c, 0x1f4] {
            let target = 0xed000000 + offset;
            e.mem.set_u32(table + offset, target);
            e.register_double(target, move |_, _| (player + 4).into_ret());
        }
        for (index, form) in [(0, actor), (2, player)] {
            let item = e.mem.alloc(16);
            e.mem.set_u32(slots + index * 4, item);
            e.mem.set_u32(item, form);
            e.mem.set_u32(item + 4, 32 + index);
            e.mem.set_u32(item + 8, 42 + index);
            e.mem.set_u8(item + 12, 70 + index as u8);
        }
        for &address in CALLS {
            e.register_double(address, |_, _| Ret::default());
        }
        e.register_double(0x0047_c850, move |_, _| (mode != 0).into_ret());
        e.register_double(0x0096_a2d0, |e, a| {
            e.mem.set_u32(a[0], 0);
            e.mem.set_u32(a[0] + 4, 0);
            a[0].into_ret()
        });
        e.register_double(0x00ec_43fb, move |_, a| {
            let value = match a[3] {
                0x0118_46d4 if mode != 7 => actor,
                0x0118_3fb4 if mode != 4 => 33,
                _ => 0,
            };
            value.into_ret()
        });
        e.register_double(0x008d_6f30, move |e, a| {
            u32::from(a[0] == player || mode == 6 || e.mem.u32(actor + 20) != 0).into_ret()
        });
        e.register_double(0x0057_5d70, move |_, _| u32::from(mode == 5).into_ret());
        e.register_double(0x005a_e3d0, |e, a| {
            let value = e.mem.u32(a[1]);
            e.mem.set_u32(a[0], value);
            Ret::default()
        });
        e.register_double(0x0089_3340, move |e, a| {
            if mode == 3 {
                e.mem.set_u32(a[0] + 20, 1);
            }
            Ret::default()
        });
        e.register_double(0x0048_39c0, |_, _| 33u32.into_ret());
        e.register_double(0x0054_cfd0, |e, a| {
            e.mem.set_u32(a[1], 1);
            e.mem.set_u32(a[2] + 8, 0x7fc00001);
            Ret::default()
        });
        e.register_double(0x0086_3db0, move |e, _| {
            if mode == 6 {
                e.mem.set_u32(game + 32, 0);
            }
            Ret::default()
        });
        for (addr, value) in [
            (0x005f_36f0, if mode == 1 { 0 } else { 22 }),
            (0x0045_43c0, 77),
            (0x0045_1010, if mode == 2 { 0 } else { 99 }),
            (0x0095_0bb0, mode & 1),
        ] {
            e.register_double(addr, move |_, _| value.into_ret());
        }
        vec![
            game,
            if mode < 2 || mode == 6 { 0 } else { array },
            if c.word(1) == 0 { 0 } else { loc },
            c.word(2),
        ]
    })
    .run()
    .assert_same();
}
