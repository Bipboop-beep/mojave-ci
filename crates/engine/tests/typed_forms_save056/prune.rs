use engine as _;
use engine_core::{
    prelude::*,
    typed::{
        diff::{Diff, Input},
        leaf::LEAVES,
    },
};
use engine_typed::forms::prune_changes;

#[test]
fn prune_uses_detach_age_and_coordinates_before_restoring_or_rewriting_references() {
    Diff::new(entry!(0x0086_27b0, prune_changes::prune_changes(Ptr)))
        .family(&LEAVES)
        .family(&engine_typed::crt::CRT)
        .goes_by_address(&[
            0x008a_81c0,
            0x008a_8150,
            0x0086_3450,
            0x0086_7e30,
            0x004b_9ba0,
            0x006b_7f20,
            0x0048_39c0,
            0x0040_1170,
            0x0054_6af0,
            0x0042_5fd0,
            0x0054_ddd0,
            0x0054_4c30,
            0x0054_4c60,
            0x0052_6100,
            0x0084_4700,
            0x0085_3130,
            0x0096_a2d0,
            0x005a_e3d0,
            0x008d_6f30,
            0x0085_5220,
            0x0085_5150,
            0x0085_7d10,
            0x0046_9860,
            0x0040_1030,
            0x0063_f7b0,
            0x0047_02f0,
            0x0043_8af0,
            0x0086_3ea0,
            0x0085_79e0,
            0x0085_72f0,
            0x0086_1c00,
            0x0085_8600,
            0x0085_79b0,
            0x006e_cd40,
            0x0053_7e90,
        ])
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]),
            Input::Of(&[0, 1, 79, 80, 101]),
            Input::Of(&[2, 4, 12]),
        ])
        .setup(|e, c| {
            let mode = c.word(0);
            let time = c.word(1);
            let bits = c.word(2);
            let game = e.mem.alloc(64);
            let changes = e.mem.alloc(16);
            let cell = e.mem.alloc(32);
            let reference = e.mem.alloc(32);
            let table = e.mem.alloc(24);
            let record = e.mem.alloc(36);
            e.map(0x0127_0000, 4096);
            e.mem.set_u32(0x0127_0a6c, mode & 1);
            e.map(0x011d_e000, 4096);
            e.map(0x011c_3000, 4096);
            e.set_global(0x011d_e45c, game);
            e.set_global(0x011c_3f2c, game);
            e.mem.set_u32(game, changes);
            e.mem.set_u8(game + 28, 7);
            e.mem.set_u32(changes, 0x4000_0000);
            e.mem.set_u32(changes + 8, bits);
            e.mem.set_u32(cell + 12, 1);
            e.mem.set_u32(reference, table);
            e.mem.set_u32(table + 16, 0xef000010);
            if mode >= 6 {
                let saved_cell = e.mem.alloc(8);
                e.mem.set_u32(changes + 4, saved_cell);
                e.mem.set_u8(saved_cell + 2, 0x39);
                e.mem
                    .set_u8(saved_cell + 3, if mode == 6 { 0x5b } else { 0x5a });
                e.mem.set_u32(saved_cell + 4, time);
            }
            if mode >= 4 {
                e.mem.set_u32(changes + 12, record);
                e.mem.set_u16(record, 32);
                e.mem.set_u8(record + 2, 0x3a);
                e.mem.set_u32(record + 4, 1);
                e.mem.set_f32(record + 8, -8192.0);
                e.mem.set_f32(record + 12, 4096.0);
                e.mem.set_u32(record + 32, 0xad002080);
            }
            e.register_double(0x008a_81c0, |e, a| e.mem.u8(a[0] + 28).into_ret());
            e.register_double(0x008a_8150, |e, a| {
                e.mem.set_u8(a[0] + 28, a[1] as u8);
                Ret::default()
            });
            e.register_double(0x0086_3450, |e, a| {
                e.mem.set_u32(a[0], 0);
                a[0].into_ret()
            });
            e.register_double(0x0086_7e30, |_, _| 100u32.into_ret());
            e.register_double(0x004b_9ba0, move |e, a| {
                u32::from(a[0] == changes || e.mem.u32(a[0]) != 0).into_ret()
            });
            e.register_double(0x006b_7f20, move |e, a| {
                let i = e.mem.u32(a[1]);
                let main = a[0] == changes;
                e.mem.set_u32(a[1], if main && i == 1 { 2 } else { 0 });
                e.mem.set_u32(a[2], i);
                let value = if main {
                    changes + (i - 1) * 8
                } else {
                    e.mem.u32(a[0] + 4)
                };
                e.mem.set_u32(a[3], value);
                Ret::default()
            });
            e.register_double(0x0048_39c0, move |_, a| {
                if a[0] == 1 { cell } else { reference }.into_ret()
            });
            e.register_double(0x0040_1170, move |_, a| {
                if a[0] == cell {
                    0x39u32
                } else if mode == 3 {
                    0x3b
                } else {
                    0x3a
                }
                .into_ret()
            });
            e.register_double(0x0054_6af0, move |_, _| time.into_ret());
            e.register_double(0x0042_5fd0, move |_, _| (mode == 0).into_ret());
            e.register_double(0x0054_ddd0, move |_, _| cell.into_ret());
            e.register_double(0x0054_4c30, move |_, a| {
                if a[0] != cell && mode == 2 {
                    3u32
                } else {
                    (-2i32) as u32
                }
                .into_ret()
            });
            e.register_double(0x0054_4c60, |_, _| 1u32.into_ret());
            e.register_double(0x0052_6100, |_, _| 20u32.into_ret());
            e.register_double(0x0084_4700, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                e.mem.set_u32(a[0] + 4, a[2]);
                Ret::default()
            });
            e.register_double(0x0085_3130, |e, a| {
                let hit = e.mem.u32(a[0]) == a[1];
                if hit {
                    e.mem.set_u32(a[2], e.mem.u32(a[0] + 4))
                }
                hit.into_ret()
            });
            e.register_double(0x00aa_3e40, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register_double(0x0096_a2d0, |_, a| a[0].into_ret());
            e.register_double(0x005a_e3d0, |e, a| {
                e.mem.set_u32(a[0], e.mem.u32(a[1]));
                Ret::default()
            });
            e.register_double(0x008d_6f30, move |_, _| {
                if mode == 2 { reference } else { cell }.into_ret()
            });
            e.register_double(0x0046_9860, |_, _| true.into_ret());
            e.register_double(0x0063_f7b0, |e, a| {
                e.mem.set_u32(a[0], 0);
                Ret::default()
            });
            e.register_double(0x0085_79e0, |e, a| {
                let at = a[0] + 20;
                let cursor = e.mem.u32(at);
                let bytes = e.mem.bytes(cursor, a[2]);
                e.mem.write(a[1], &bytes);
                e.mem.set_u32(at, cursor + a[2]);
                Ret::default()
            });
            e.register_double(0x0086_1c00, move |_, a| {
                if mode == 5 { 2u32 } else { a[1] }.into_ret()
            });
            e.register_double(0x0085_8600, |e, a| {
                let buf = e.mem.alloc(a[1]);
                e.mem.set_u32(a[0] + 20, buf);
                buf.into_ret()
            });
            e.register_double(0x0085_79b0, |e, a| {
                let at = a[0] + 20;
                let cursor = e.mem.u32(at);
                let bytes = e.mem.bytes(a[1], a[2]);
                e.mem.write(cursor, &bytes);
                e.mem.set_u32(at, cursor + a[2]);
                Ret::default()
            });
            e.register_double(0x006e_cd40, |e, a| {
                e.mem.set_u32(a[0] + 4, a[1]);
                Ret::default()
            });
            e.register_double(0x0053_7e90, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                a[0].into_ret()
            });
            for addr in [
                0x0085_5220,
                0x0085_5150,
                0x0085_7d10,
                0x0040_1030,
                0x0047_02f0,
                0x0043_8af0,
                0x0086_3ea0,
                0x0085_72f0,
                0xef000010,
            ] {
                e.register_double(addr, |_, _| Ret::default());
            }
            vec![game]
        })
        .run()
        .assert_same();
}
