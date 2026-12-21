use engine as _;
use engine_core::{
    prelude::*,
    typed::{
        diff::{Diff, Input},
        leaf::LEAVES,
    },
};
use engine_typed::forms::save_cells;
#[test]
fn restores_interior_ids_and_consumes_only_matching_exterior_records() {
    Diff::new(entry!(0x0085_9690,save_cells::restore_cell(Ptr,Ptr)->bool))
        .family(&LEAVES)
        .goes_by_address(&[
            0x0047_c850,
            0x0085_8730,
            0x0042_5fd0,
            0x0054_ddd0,
            0x0085_3130,
            0x0085_98d0,
            0x0040_5430,
            0x0047_0470,
            0x0047_02f0,
            0x0054_4c30,
            0x0054_4c60,
            0x0090_5330,
            0x0063_f7b0,
            0x0040_1030,
        ])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6]), Input::Of(&[0, 1])])
        .setup(|e, c| {
            let mode = c.word(0);
            let loaded = c.word(1);
            let game = e.mem.alloc(32);
            let cell = e.mem.alloc(32);
            let world = e.mem.alloc(32);
            let list = e.mem.alloc(24);
            e.mem.set_u32(game + 8, 17);
            e.mem.set_u32(game + 12, 18);
            e.mem.set_u32(cell + 12, 123);
            e.mem.set_u32(world + 12, 234);
            for i in 0..3 {
                let node = list + i * 8;
                let item = e.mem.alloc(12);
                e.mem.set_u32(item, 31 + i);
                e.mem
                    .set_u32(item + 4, if mode == 5 && i == 1 { 2 } else { u32::MAX });
                e.mem.set_u32(item + 8, 3);
                e.mem.set_u32(
                    node,
                    if mode == 3 || (mode == 2 && i == 1) || mode == 6 {
                        0
                    } else {
                        item
                    },
                );
                e.mem
                    .set_u32(node + 4, if i == 2 || mode == 6 { 0 } else { node + 8 });
            }
            e.register_double(0x0047_c850, move |_, _| (mode != 0).into_ret());
            e.register_double(0x0085_8730, move |_, _| loaded.into_ret());
            e.register_double(0x0042_5fd0, move |_, _| (mode < 4).into_ret());
            e.register_double(0x0054_ddd0, move |_, _| world.into_ret());
            e.register_double(0x0085_3130, move |e, a| {
                e.mem.set_u32(a[2], list);
                (mode != 1).into_ret()
            });
            e.register_double(0x0054_4c30, |_, _| (-1i32).into_ret());
            e.register_double(0x0054_4c60, |_, _| 3u32.into_ret());
            e.register_double(0x0063_f7b0, |e, a| {
                let next = e.mem.u32(a[0] + 4);
                let pair = if next == 0 {
                    [0, 0]
                } else {
                    [e.mem.u32(next), e.mem.u32(next + 4)]
                };
                e.mem.set_u32(a[0], pair[0]);
                e.mem.set_u32(a[0] + 4, pair[1]);
                Ret::default()
            });
            e.register_double(0x0090_5330, |e, a| {
                let next = e.mem.u32(a[0] + 4);
                let after = e.mem.u32(next + 4);
                e.mem.set_u32(a[0] + 4, after);
                Ret::default()
            });
            for addr in [
                0x0085_98d0,
                0x0040_5430,
                0x0047_0470,
                0x0047_02f0,
                0x0040_1030,
            ] {
                e.register_double(addr, |_, _| Ret::default());
            }
            vec![game, cell]
        })
        .run()
        .assert_same();
}
