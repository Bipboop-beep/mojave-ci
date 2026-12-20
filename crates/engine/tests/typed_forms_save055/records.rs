use engine as _;
use engine_core::{
    prelude::*,
    typed::{
        diff::{Diff, Input},
        leaf::LEAVES,
    },
};
use engine_typed::forms::save_records;
#[test]
fn plugin_count_and_name_lengths_use_the_low_byte() {
    Diff::new(entry!(0x0085_b240, save_records::write_plugins(Ptr, Ptr)))
        .goes_by_address(&[
            0x0051_f550,
            0x0047_20a0,
            0x0085_7b50,
            0x0046_5010,
            0x0089_1170,
            0x0044_a670,
            0x0085_58a0,
        ])
        .inputs(&[Input::Of(&[0, 1, 0x103]), Input::Of(&[0, 1])])
        .setup(|e, c| {
            let count = c.word(0);
            let game = e.mem.alloc(0x48);
            let file = e.mem.alloc(0x300);
            let names = e.mem.alloc(0x300);
            e.map(0x011c_3000, 0x1000);
            e.mem.set_u32(0x011c_3f2c, 0x1234);
            e.mem.set_u32(game + 0x44, c.word(1));
            e.mem.set_u32(file, 4);
            e.register_double(0x0051_f550, move |_, _| count.into_ret());
            e.register_double(0x0047_20a0, |e, a| {
                e.mem.u32(a[0]).wrapping_sub(6).into_ret()
            });
            e.register_double(0x0046_5010, move |_, a| (names + a[1] * 256).into_ret());
            e.register_double(0x0089_1170, |_, a| a[0].into_ret());
            e.register_double(0x0044_a670, move |_, a| {
                [0xffu32, 0x100, 0x105][((a[0] - names) / 256) as usize].into_ret()
            });
            e.register_double(0x0085_7b50, |e, a| {
                let pos = e.mem.u32(a[1]);
                let bytes = e.mem.bytes(a[2], a[3]);
                e.mem.write(a[1] + pos, &bytes);
                e.mem.set_u32(a[1], pos + a[3]);
                a[3].into_ret()
            });
            e.register_double(0x0085_58a0, |_, _| Ret::default());
            vec![game, file]
        })
        .run()
        .assert_same();
}
#[test]
fn created_cells_match_both_signed_coordinates_before_removal() {
    Diff::new(entry!(0x0086_1640,save_records::take_exterior_id(Ptr,u32,i32,i32)->u32))
        .family(&LEAVES)
        .goes_by_address(&[0x0085_3130, 0x0090_5330, 0x0040_1030])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            let game = e.mem.alloc(0x14);
            let list = e.mem.alloc(24);
            let mode = c.word(0);
            e.mem.set_u32(game + 0x10, mode);
            for i in 0..3 {
                let record = e.mem.alloc(12);
                e.mem.set_u32(record, 0xff00_1111 + i);
                e.mem
                    .set_u32(record + 4, if mode == 2 { 1 } else { u32::MAX });
                e.mem.set_u32(
                    record + 8,
                    if i == 2 && mode == 4 { 0x8000_0000 } else { 0 },
                );
                e.mem.set_u32(list + 8 * i, if i == 1 { 0 } else { record });
                e.mem
                    .set_u32(list + 8 * i + 4, if i == 2 { 0 } else { list + 8 * i + 8 });
            }
            e.register_double(0x0085_3130, move |e, a| {
                e.mem.set_u32(a[2], list);
                (mode != 1).into_ret()
            });
            e.register_double(0x0090_5330, |e, a| {
                let removed = e.mem.u32(a[1]);
                e.mem.set_u32(removed, 0);
                Ret::default()
            });
            e.register_double(0x0040_1030, |_, _| Ret::default());
            vec![game, 0x1234, u32::MAX, 0x8000_0000]
        })
        .run()
        .assert_same();
}
