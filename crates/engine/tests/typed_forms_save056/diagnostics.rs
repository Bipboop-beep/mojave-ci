use engine as _;
use engine_core::{
    prelude::*,
    typed::{
        diff::{Diff, Input},
        leaf::LEAVES,
    },
};
use engine_typed::forms::save_diagnostics;
#[test]
fn cell_test_uses_interior_or_grid_and_saves_every_fiftieth_call() {
    Diff::new(entry!(
        0x0086_1f20,
        save_diagnostics::test_all_cells(Ptr, u32)
    ))
    .goes_by_address(&[
        0x0045_3980,
        0x005f_36f0,
        0x0045_9470,
        0x0054_b5b0,
        0x0057_5d70,
        0x008d_6f30,
        0x0043_0830,
        0x0046_98a0,
        0x0057_5830,
        0x0040_6d00,
        0x0085_6ca0,
    ])
    .inputs(&[
        Input::Of(&[3, 4, 5, 6]),
        Input::Of(&[0, 49, 50, (-50i32) as u32, i32::MAX as u32]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, c| {
        let mode = c.word(0);
        let interior = c.word(2);
        let r = e.mem.alloc(32);
        let table = e.mem.alloc(512);
        e.mem.set_u32(r, table);
        e.mem.set_u32(table + 0x1f4, 0xee0001f4);
        e.mem.set_f32(r + 12, -123.25);
        e.register_double(0xee0001f4, |_, a| (a[0] + 4).into_ret());
        for page in [0x011d_e000, 0x011c_a000, 0x011c_3000, 0x0101_7000] {
            e.map(page, 4096);
        }
        for (addr, value) in [
            (0x011d_e500, c.word(1)),
            (0x011d_ea10, 17),
            (0x011d_ea3c, r),
            (0x011c_a268, 19),
            (0x011c_3f2c, 20),
        ] {
            e.mem.set_u32(addr, value);
        }
        e.mem.set_f64(0x0101_7b70, 1000.0);
        for (addr, value) in [
            (0x0045_3980, 3),
            (0x005f_36f0, interior),
            (0x0057_5d70, 81),
            (0x008d_6f30, 44),
            (0x0043_0830, r + 16),
            (0x0046_98a0, r),
        ] {
            e.register_double(addr, move |_, _| value.into_ret());
        }
        e.register_double(0x0045_9470, |_, a| a[1].into_ret());
        e.register_double(0x0057_5830, |e, a| {
            let data = e.mem.bytes(a[1], 12);
            e.mem.write(a[0] + 4, &data);
            Ret::default()
        });
        e.register_double(0x0040_6d00, |e, a| {
            e.mem.set_u32(a[0], a[3]);
            Ret::default()
        });
        e.register_double(0x0085_6ca0, |e, a| {
            e.mem.set_u32(0x011d_e500, e.mem.u32(a[2]).wrapping_add(1));
            true.into_ret()
        });
        e.register_double(0x0054_b5b0, |_, _| Ret::default());
        vec![1, mode]
    })
    .run()
    .assert_same();
}
#[test]
fn corrupt_transform_restores_actor_extra_or_default_and_rechecks_original_angles() {
    Diff::new(entry!(
        0x0086_24e0,
        save_diagnostics::repair_transform(Ptr, Ptr)
    ))
    .family(&LEAVES)
    .goes_by_address(&[
        0x0043_0830,
        0x0086_2430,
        0x005b_5e40,
        0x0057_5830,
        0x0057_57d0,
        0x0057_3800,
        0x005d_43c0,
        0x0041_0220,
        0x0057_5700,
        0x0041_b320,
        0x00ec_43fb,
    ])
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8]),
        Input::Of(&[0, 1, 2, 3]),
    ])
    .setup(|e, c| {
        let mode = c.word(0);
        let r = e.mem.alloc(128);
        let table = e.mem.alloc(0x2a0);
        e.mem.set_u32(r, table);
        e.mem.set_u32(r + 12, 42);
        e.map(0x011f_4000, 4096);
        e.mem.set_u32(0x011f_426c, 0x80000000);
        for (bit, offset) in [(1, 16), (2, 32)] {
            if c.word(1) & bit != 0 {
                e.mem.set_u32(r + offset, 0x7fc00042);
            }
        }
        for (slot, value) in [
            (0x1f4, r + 16),
            (0x100, u32::from(mode <= 4)),
            (0x290, u32::from(mode != 4)),
            (0x298, u32::from(mode == 1)),
            (0x294, u32::from(mode == 2)),
        ] {
            let target = 0xed000000 + slot;
            e.mem.set_u32(table + slot, target);
            e.register_double(target, move |_, _| value.into_ret());
        }
        for slot in [0x170, 0x16c] {
            let target = 0xed000000 + slot;
            e.mem.set_u32(table + slot, target);
            e.register_double(target, move |e, a| {
                e.mem.set_u32(a[1] + 8, slot);
                (r + 48).into_ret()
            });
        }
        for (addr, value) in [
            (0x0043_0830, r + 32),
            (0x005d_43c0, r + 68),
            (0x0041_0220, u32::from(mode >= 5)),
            (0x0041_b320, u32::from(mode >= 6)),
        ] {
            e.register_double(addr, move |_, _| value.into_ret());
        }
        e.register_double(0x0086_2430, |e, a| e.mem.f32(a[1]).is_nan().into_ret());
        e.register_double(0x00ec_43fb, move |_, a| {
            u32::from(matches!((mode, a[3]), (6, 0x0118_3fb4) | (7, 0x0118_3fd0))).into_ret()
        });
        e.register_double(0x0057_5830, |e, a| {
            let data = e.mem.bytes(a[1], 12);
            e.mem.write(a[0] + 16, &data);
            Ret::default()
        });
        e.register_double(0x0057_5700, |e, a| {
            e.mem.set_u32(a[0] + 32, a[1]);
            Ret::default()
        });
        for addr in [0x005b_5e40, 0x0057_57d0, 0x0057_3800] {
            e.register_double(addr, |_, _| Ret::default());
        }
        vec![1, if mode == 0 { 0 } else { r }]
    })
    .run()
    .assert_same();
}
