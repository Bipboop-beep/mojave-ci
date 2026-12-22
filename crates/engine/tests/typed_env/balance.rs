use super::*;
use env::balance;

trait ArrowCases {
    fn arrow_cases(self) -> Diff;
}
impl ArrowCases for Diff {
    fn arrow_cases(self) -> Diff {
        self.family(&env::ENV)
            .family(&engine_core::typed::leaf::LEAVES)
            .family(&engine_typed::dispatch::DISPATCH)
            .family_with_doubles(&engine_typed::cell_refs::CELL_REFS)
            .family(&engine_typed::distant_terrain::DISTANT_TERRAIN)
            .family(&engine_typed::game_update::GAME_UPDATE)
            .translation_calls_plainly(&[0x0065_3290])
            .goes_by_address(&[
                0x0040_1000,
                0x005d_3d10,
                0x004b_5400,
                0x00cb_2d90,
                0x00cb_21e0,
                0x00cb_2240,
                0x005d_bf20,
                0x0062_7920,
                0x00ca_85f0,
                0x00c9_c1d0,
                0x0056_0d80,
                0x0056_1690,
                0x0040_1030,
                0x0090_5330,
            ])
            .inputs(&[
                Input::Of(&[0, 1, 2, 3, 4, 5, 6]),
                Input::Of(&[0, 1, 2, u32::MAX]),
                Input::Of(&[0x3f80_0000, 0x4000_0000, 0x7f80_0123]),
            ])
            .setup(|e, c| {
                let mode = c.word(0);
                let source = e.mem.alloc(16);
                let object = e.mem.alloc(32);
                let link = e.mem.alloc(20);
                let body = e.mem.alloc(12);
                let rigid = e.mem.alloc(64);
                let table = e.mem.alloc(0xf8);
                let record = e.mem.alloc(16);
                let list = 0x011c_c408;
                e.map(0x011c_c000, 0x4000);
                e.map(0x0101_1000, 4096);
                e.map(0x0101_6000, 8192);
                e.mem.set_f32(0x0101_6088, 1.5);
                e.mem.set_f32(0x0101_6248, 0.5);
                e.mem.set_f32(0x0101_7718, 3.0);
                e.mem.set_f32(0x011c_f8b4, 1.0);
                e.mem.set_f32(source, 2.0);
                e.mem.set_f32(source + 4, -4.0);
                if mode != 1 {
                    e.mem.set_u32(object + 28, link);
                }
                e.mem.set_u32(link, table);
                if mode != 2 {
                    e.mem.set_u32(link + 16, body);
                }
                e.mem.set_u32(body, table);
                e.mem.set_u32(body + 8, rigid);
                e.mem.set_u32(table + 8, 0x0f01_8300);
                e.mem.set_u32(table + 0xec, 0x0f01_8310);
                e.mem.set_u32(table + 0xf4, 0x0f01_8320);
                e.register_double(0x0f01_8300, |_, _| 0x0120_43f8u32.into_ret());
                e.register_double(0x0f01_8310, |e, a| {
                    for (i, x) in [5.0, 1.5, -2.0, 0.0].into_iter().enumerate() {
                        e.mem.set_f32(a[1] + 4 * i as u32, x);
                    }
                    a[1].into_ret()
                });
                e.register_double(0x0f01_8320, |_, a| a[1].into_ret());
                if mode != 3 {
                    let slot = if mode == 5 {
                        let next = e.mem.alloc(8);
                        e.mem.set_u32(list + 4, next);
                        next
                    } else {
                        list
                    };
                    e.mem.set_u32(slot, record);
                    if mode != 6 {
                        e.mem.set_u32(record, body);
                        e.mem
                            .set_u32(record + 4, if mode == 0 { 0 } else { object });
                    }
                    e.mem.set_u32(record + 8, c.word(2));
                    e.mem.set_u32(record + 12, c.word(1));
                }
                e.register_double(0x0040_1000, |e, a| e.mem.alloc(a[0]).into_ret());
                e.register_double(0x005d_3d10, |_, _| 0u32.into_ret());
                e.register_double(0x004b_5400, |_, _| 2.0f32.into_ret());
                e.register_double(0x005a_e3d0, |e, a| {
                    e.mem.set_u32(a[0], e.mem.u32(a[1]));
                    Ret::default()
                });
                for address in [
                    0x0056_ded0,
                    0x0062_1990,
                    0x00cb_2d90,
                    0x00cb_21e0,
                    0x00c9_c1d0,
                    0x0040_1030,
                ] {
                    e.register_double(address, |_, _| Ret::default());
                }
                e.register_double(0x00cb_2240, |e, a| {
                    let mut bytes = [0; 16];
                    e.mem.read(a[2] + 48, &mut bytes);
                    e.mem.write(a[0] + 48, &bytes);
                    Ret::default()
                });
                e.register_double(0x0056_0d80, move |_, _| (rigid + 32).into_ret());
                for (address, target) in [(0x00ca_85f0, rigid), (0x0056_1690, rigid + 16)] {
                    e.register_double(address, move |e, a| {
                        let mut bytes = [0; 16];
                        e.mem.read(a[1], &mut bytes);
                        e.mem.write(target, &bytes);
                        Ret::default()
                    });
                }
                e.register_double(0x0090_5330, move |e, a| {
                    assert_eq!(a[0], list);
                    assert_eq!(e.mem.u32(a[1]), record);
                    e.mem.set_u32(list, 0);
                    Ret::default()
                });
                vec![source, if mode == 0 { 0 } else { object }]
            })
    }
}
#[test]
fn lodge() {
    Diff::new(entry!(0x0062_a7e0, balance::lodge(Ptr, Ptr)))
        .arrow_cases()
        .goes_by_address(&[0x005a_e3d0, 0x0062_1990])
        .run()
        .assert_same();
}
#[test]
fn dislodge() {
    Diff::new(entry!(0x0062_ab60, balance::dislodge(Ptr, Ptr)))
        .arrow_cases()
        .goes_by_address(&[0x0062_1990])
        .run()
        .assert_same();
}
