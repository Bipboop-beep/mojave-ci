use engine as _;
use engine_core::{
    prelude::*,
    typed::diff::{Diff, Input},
};
use engine_typed::forms::load_location;

#[test]
fn actor_and_extra_data_locations_preserve_version_and_update_physics() {
    const CALLS: &[u32] = &[
        0x008a_81c0,
        0x008a_8150,
        0x0057_5830,
        0x0057_57d0,
        0x0057_5700,
        0x0045_34f0,
        0x0057_3800,
        0x005d_43c0,
        0x0041_0220,
        0x0041_b320,
        0x00ec_43fb,
        0x0043_fcd0,
        0x0093_06d0,
        0x005c_0860,
        0x0056_20e0,
        0x0044_0460,
        0x0056_fa00,
        0x0043_fa80,
        0x00c6_bd00,
        0x0043_d410,
        0x00a5_9c60,
    ];
    Diff::new(entry!(0x0085_7d10,load_location::restore_location(Ptr,Ptr,bool)->bool))
        .goes_by_address(CALLS)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9]),
            Input::Of(&[0, 1]),
        ])
        .setup(|e, c| {
            let mode = c.word(0);
            let buffer = e.mem.alloc(32);
            e.mem.set_u8(buffer + 0x1c, 0x9a);
            let reference = e.mem.alloc(0x50);
            let table = e.mem.alloc(0x29c);
            e.mem.set_u32(reference, table);
            let xyz = e.mem.alloc(12);
            for i in 0..3 {
                e.mem.set_u32(xyz + 4 * i, 0x3f80_0000 + i);
            }
            for &addr in CALLS {
                e.register_double(addr, |_, _| Ret::default());
            }
            e.register_double(0x008a_81c0, |e, a| e.mem.u8(a[0] + 0x1c).into_ret());
            e.register_double(0x008a_8150, |e, a| {
                e.mem.set_u8(a[0] + 0x1c, a[1] as u8);
                Ret::default()
            });
            for (slot, value) in [
                (0x100, u32::from(mode < 5)),
                (0x290, u32::from(mode != 4)),
                (0x298, if mode == 1 { 0x111 } else { 0 }),
                (0x294, if mode == 2 || mode == 3 { 0x222 } else { 0 }),
                (0x1f4, xyz),
            ] {
                let address = 0x00ff_a000 + slot;
                e.mem.set_u32(table + slot, address);
                e.register_double(address, move |_, _| value.into_ret());
            }
            for slot in [0x170, 0x16c] {
                let address = 0x00ff_a000 + slot;
                e.mem.set_u32(table + slot, address);
                e.register_double(address, move |e, a| {
                    for i in 0..3 {
                        e.mem.set_u32(a[1] + 4 * i, 0x7fc0_0000 + slot + i);
                    }
                    xyz.into_ret()
                });
            }
            for (addr, value) in [
                (0x005d_43c0, u32::from(mode != 5)),
                (0x0041_0220, u32::from(mode == 6 || mode == 8)),
                (0x0041_b320, u32::from(mode >= 7)),
                (0x0043_fcd0, u32::from(mode != 1)),
                (0x0093_06d0, u32::from(mode != 6)),
                (0x005c_0860, u32::from(mode == 8)),
            ] {
                e.register_double(addr, move |_, _| value.into_ret());
            }
            e.register_double(0x00ec_43fb, move |_, a| {
                match a[3] {
                    0x0118_3fb4 if mode == 7 => 0x1234u32,
                    0x0118_3fd0 if mode == 8 => 0x2345,
                    0x0118_4920 if mode != 2 => 0x3456,
                    _ => 0,
                }
                .into_ret()
            });
            e.register_double(0x0056_fa00, |_, a| a[1].into_ret());
            vec![buffer, reference, c.word(1)]
        })
        .run()
        .assert_same();
}
