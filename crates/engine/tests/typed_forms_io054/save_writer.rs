use engine as _;
use engine_core::{
    prelude::*,
    typed::{
        diff::{Diff, Input},
        leaf::LEAVES,
    },
};
use engine_typed::forms::save_writer;

#[test]
fn save_handles_refusal_autosaves_measurement_live_and_buffered_changes() {
    const CALLS: &[u32] = &[
        0x0040_4eb0,
        0x0040_4ee0,
        0x0047_c850,
        0x0086_16f0,
        0x0040_8b20,
        0x004c_69f0,
        0x0070_52f0,
        0x00c3_e310,
        0x0086_27b0,
        0x0085_7370,
        0x0040_1000,
        0x0085_5660,
        0x0086_20f0,
        0x0085_6850,
        0x0086_1130,
        0x0085_b240,
        0x0047_20a0,
        0x0085_7b50,
        0x0085_8030,
        0x004b_9ba0,
        0x006b_7f20,
        0x008d_f040,
        0x0085_79e0,
        0x0085_5970,
        0x0048_39c0,
        0x0040_1170,
        0x0085_91b0,
        0x0085_7230,
        0x0085_a450,
        0x0085_8600,
        0x0085_a520,
        0x0085_86a0,
        0x0085_8700,
        0x0085_8570,
        0x0086_1d10,
        0x0085_5ba0,
        0x0085_7250,
        0x0085_7210,
        0x0086_2150,
        0x0085_78b0,
        0x00c3_e340,
    ];
    Diff::new(entry!(0x0085_6ca0,save_writer::save_game(Ptr,Ptr,Ptr,bool)->bool))
        .family(&LEAVES)
        .goes_by_address(CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
        .setup(|e, c| {
            let mode = c.word(0);
            for at in [0x0101_6000, 0x011d_e000, 0x0120_2000, 0x010a_2000] {
                e.map(at, 0x1000);
            }
            let game = e.mem.alloc(0x98);
            let file = e.mem.alloc(0x100);
            let form = e.mem.alloc(8);
            let table = e.mem.alloc(0x5c);
            e.mem.set_u32(file, table);
            e.mem.set_u32(file + 4, 0x10);
            e.mem.set_u32(form, table);
            for (slot, value) in [
                (0x14, 0u32),
                (0x18, 0x1234),
                (0x50, if mode == 6 { 0xffff } else { 5 }),
                (0x58, 0),
            ] {
                e.mem.set_u32(table + slot, 0x00ff_a000 + slot);
                e.register_double(0x00ff_a000 + slot, move |_, _| value.into_ret());
            }
            let map = e.mem.alloc(16);
            let buffer = e.mem.alloc(16);
            e.mem.set_u32(game, map);
            e.mem.set_u32(game + 0x44, 0);
            e.mem.set_u32(0x011d_e45c, game);
            e.mem.set_u32(map, 0x101);
            e.mem.set_u32(map + 4, buffer);
            e.mem.set_u32(map + 8, 0x202);
            e.mem.set_u32(map + 12, 0);
            for &addr in CALLS {
                e.register_double(addr, |_, _| Ret::default());
            }
            e.register_double(0x0047_c850, move |_, _| (mode == 3).into_ret());
            e.register_double(0x0086_16f0, move |_, _| (mode >= 4).into_ret());
            e.register_double(0x0040_8b20, move |_, _| (mode != 2).into_ret());
            e.register_double(0x0085_7370, move |_, _| file.into_ret());
            e.register_double(0x0040_1000, |e, a| e.mem.alloc(a[0]).into_ret());
            e.register_double(0x0085_5660, |_, a| a[0].into_ret());
            e.register_double(0x0047_20a0, |e, a| e.mem.u32(a[0] + 4).into_ret());
            e.register_double(0x004b_9ba0, move |_, _| {
                if mode >= 4 { 3u32 } else { 0 }.into_ret()
            });
            e.register_double(0x006b_7f20, |e, a| {
                let pos = e.mem.u32(a[1]);
                e.mem.set_u32(a[1], pos - 1);
                e.mem
                    .set_u32(a[2], if pos == 3 { 0 } else { 0xff00_0000 + pos });
                e.mem.set_u32(a[3], a[0] + (pos % 2) * 8);
                Ret::default()
            });
            e.register_double(0x0085_79e0, move |e, a| {
                e.mem
                    .set_u32(a[1], if mode == 5 { 0x1234_0000 } else { 0x1234_0004 });
                Ret::default()
            });
            e.register_double(0x0085_7b50, |e, a| {
                if a[1] == 0 {
                    // Measurement counts the bytes without opening a stream.
                    let total = e.mem.u32(a[0] + 0x94).wrapping_add(a[3]);
                    e.mem.set_u32(a[0] + 0x94, total);
                    return a[3].into_ret();
                }
                let at = e.mem.u32(a[1] + 4);
                let bytes = e.mem.bytes(a[2], a[3]);
                e.mem.write(a[1] + at, &bytes);
                e.mem.set_u32(a[1] + 4, at + a[3]);
                a[3].into_ret()
            });
            e.register_double(0x0048_39c0, move |_, _| {
                if mode == 4 { 0 } else { form }.into_ret()
            });
            e.register_double(0x0085_91b0, |_, a| (a[2] | 0x8000_0000).into_ret());
            e.register_double(0x0085_a450, |_, _| 1u32.into_ret());
            e.register_double(0x0085_8600, move |_, _| buffer.into_ret());
            if mode == 7 {
                e.register_double(0x0086_1130, |_, _| {
                    use engine_core::save_picture as later;
                    later::on_for_tests(Some(true));
                    later::begin();
                    later::allow(true);
                    later::deferred(8);
                    later::shot(2, 2);
                    assert!(later::end());
                    later::at(77, vec![0x33; 12]);
                    later::on_for_tests(None);
                    Ret::default()
                });
            }
            vec![
                game,
                0,
                if mode == 0 { 0 } else { 0x9876 },
                u32::from(mode >= 5),
            ]
        })
        .run()
        .assert_same();
}
