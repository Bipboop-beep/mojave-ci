use engine_core::{
    entry,
    typed::diff::{Diff, Input},
    Ptr, Ret,
};
use engine_typed::forms::save_manager;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

#[test]
fn construct_seeds_both_arrays_even_when_an_allocation_fails() {
    Diff::new(entry!(0x0085_6380,save_manager::construct(Ptr)->Ptr))
        .goes_by_address(&[
            0x0096_a2d0,
            0x0040_4eb0,
            0x0040_4ee0,
            0x0040_1000,
            0x0085_4ea0,
            0x0085_52b0,
            0x0085_53e0,
            0x0085_5550,
            0x0086_35a0,
            0x0086_4240,
            0x0040_3d30,
            0x0086_20f0,
            0x0085_6850,
        ])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10])])
        .setup(|e, c| {
            let fail = c.word(0);
            e.map(0x011d_e000, 0x1000);
            let game = e.mem.alloc(0x1c8);
            e.mem.write(game, &[0xa5; 0x1c8]);
            let count = e.mem.alloc(4);
            e.mem.set_u32(count, 0);
            e.register_double(0x0040_1000, move |e, a| {
                assert_eq!(e.global::<u32>(0x011d_e45c), game);
                let n = e.mem.u32(count) + 1;
                e.mem.set_u32(count, n);
                ret(if n == fail { 0 } else { e.mem.alloc(a[0] + 4) })
            });
            for at in [
                0x0085_4ea0,
                0x0085_52b0,
                0x0085_53e0,
                0x0085_5550,
                0x0086_35a0,
            ] {
                e.register_double(at, |_, a| ret(a[0] + 4));
            }
            e.register_double(0x0086_4240, |e, a| {
                assert_eq!(e.mem.u32(a[2]), 0);
                ret(0)
            });
            e.register_double(0x0096_a2d0, |e, a| {
                e.mem.write(a[0], &[0; 8]);
                ret(a[0])
            });
            e.register_double(0x0040_3d30, |e, a| {
                e.mem.write(a[0], &[0; 16]);
                ret(a[0])
            });
            e.register_double(0x0086_20f0, |e, a| {
                e.mem.set_u8(a[0] + 0x75, 23);
                ret(0)
            });
            e.register_double(0x0085_6850, |e, a| {
                let v = e.mem.u8(a[0] + 0x75);
                e.mem.set_u8(a[0] + 0x80, v);
                ret(0)
            });
            e.register_double(0x0040_4eb0, |_, a| ret(a[0]));
            e.register_double(0x0040_4ee0, move |e, _| {
                assert_eq!(e.mem.u32(count), 10);
                ret(0)
            });
            vec![game]
        })
        .run()
        .assert_same();
}

#[test]
fn destroy_reloads_released_arrays_and_deletes_the_returned_list_item() {
    Diff::new(entry!(0x0085_6870, save_manager::destroy(Ptr)))
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(&[
            0x0040_1030,
            0x0086_3db0,
            0x0090_5330,
            0x0047_02f0,
            0x0047_0470,
            0x0046_ffb0,
        ])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            let mode = c.word(0);
            let game = e.mem.alloc(0x1c8);
            e.mem.write(game, &[0; 0x1c8]);
            let table = e.mem.alloc(4);
            e.mem.set_u32(table, 0x00ff_a100);
            let replacement = e.mem.alloc(4);
            e.mem.set_u32(replacement, table);
            if mode != 0 {
                for offset in [
                    0, 8, 12, 16, 0x50, 0x58, 0x5c, 0x60, 0x64, 0x78, 0x7c, 0x1c4,
                ] {
                    let object = e.mem.alloc(4);
                    e.mem.set_u32(object, table);
                    e.mem.set_u32(game + offset, object);
                }
                let list = e.mem.alloc(8);
                e.mem.set_u32(game + 0x70, list);
                e.mem
                    .set_u32(list, if mode == 1 { 0 } else { e.mem.u32(game + 8) });
                e.mem.set_u32(list + 4, 0);
            }
            e.register_double(0x0086_3db0, move |e, a| {
                if mode == 3 {
                    let field = if a[0] == e.mem.u32(game + 0x78) {
                        0x78
                    } else {
                        0x7c
                    };
                    e.mem
                        .set_u32(game + field, if field == 0x78 { 0 } else { replacement });
                }
                ret(0)
            });
            e.register_double(0x0090_5330, move |e, a| {
                e.mem.set_u32(a[0], 0);
                e.mem.set_u32(a[1], if mode == 3 { replacement } else { 0 });
                ret(0)
            });
            for at in [
                0x00ff_a100,
                0x0040_1030,
                0x0047_02f0,
                0x0047_0470,
                0x0046_ffb0,
            ] {
                e.register_double(at, |_, _| ret(0));
            }
            vec![game]
        })
        .run()
        .assert_same();
}
