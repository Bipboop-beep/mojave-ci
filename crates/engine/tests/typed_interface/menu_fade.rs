use engine_core::{
    entry,
    typed::{
        diff::{Diff, Input},
        leaf,
    },
    Ptr, Ret,
};
use engine_typed::interface::menu_fade;

#[test]
fn advance_fades() {
    Diff::new(entry!(0x0071_1ea0, menu_fade::advance_fades(Ptr)))
        .family(&leaf::LEAVES)
        .goes_by_address(&[
            0x0040_4eb0,
            0x0040_4ee0,
            0x0087_7720,
            0x0058_6150,
            0x0057_cbe0,
            0x00a0_3c90,
            0x0071_2380,
            0x0071_6660,
            0x0040_8840,
            0x0071_4f70,
            0x0070_37c0,
            0x00a0_1230,
            0x0070_0320,
            0x0056_c7f0,
            0x004e_3270,
            0x0071_23f0,
            0x0071_23a0,
            0x0045_1530,
            0x00a2_37b0,
            0x004b_71d0,
            0x0045_0f90,
            0x00a0_4640,
        ])
        .inputs(&[
            Input::Of(&[0, 2, 8]),
            Input::Of(&[0x3e80_0000, 0x3f80_0000, 0xbf80_0000, 0x7f80_0042]),
            Input::Of(&[0, 1, 2, 3, 4, 5, 6]),
        ])
        .setup(|e, c| {
            let mode = c.word(2);
            let kind = c.word(0);
            let value = c.word(1);
            e.map(0x0101_2000, 4096);
            e.mem.set_u64(0x0101_2070, 1f64.to_bits());
            e.map(0x011d_8000, 0x7000);
            let manager = e.mem.alloc(0x150);
            let holder = e.mem.alloc(8);
            let menu = e.mem.alloc(0x28);
            let tile = e.mem.alloc(0x30);
            let table = e.mem.alloc(4);
            let node = e.mem.alloc(8);
            let tail = e.mem.alloc(8);
            e.mem.set_u32(manager + 12, 4);
            e.mem.set_u32(manager + 0x28, tile);
            e.mem.set_u32(manager + 0x14c, 0x1234);
            e.mem.set_u32(holder + 4, if mode == 0 { 0 } else { node });
            e.mem.set_u32(node, tail);
            e.mem.set_u32(node + 4, tile);
            e.mem.set_u32(tail + 4, tile);
            e.mem.set_u32(menu + 4, tile);
            e.mem.set_u32(tile, table);
            e.mem.set_u32(table, 0x0310_0000);
            for a in [
                0x0040_4eb0,
                0x0040_4ee0,
                0x0070_37c0,
                0x0070_0320,
                0x0071_2450,
                0x0071_23f0,
                0x0071_23a0,
                0x00a2_37b0,
                0x0045_0f90,
                0x00a0_4640,
                0x0310_0000,
            ] {
                e.register_double(a, |_, _| Ret::default());
            }
            let top = if mode == 4 { 0x3eb } else { 0 };
            for (addr, eax) in [
                (0x0087_7720, 0x8765),
                (0x0058_6150, holder),
                (0x00a0_3c90, menu),
                (0x0071_2380, u32::from(mode == 1)),
                (0x0059_bb30, kind),
                (0x0071_4f00, top),
                (0x00a0_1230, u32::from(mode == 2)),
                (0x0056_c7f0, tile + 4),
                (0x004e_3270, 0x1234),
                (0x0045_1530, u32::from(mode == 5)),
                (0x004b_71d0, u32::from(mode == 6)),
            ] {
                e.register_double(addr, move |_, _| Ret {
                    eax,
                    ..Ret::default()
                });
            }
            e.register_double(0x0071_4f70, move |_, a| Ret {
                eax: if a[1] == 0 { top } else { 0 },
                ..Ret::default()
            });
            e.register_double(0x0057_cbe0, |e, a| {
                let at = e.mem.u32(a[1]);
                let next = e.mem.u32(at);
                e.mem.set_u32(a[1], next);
                Ret {
                    eax: at + 4,
                    ..Ret::default()
                }
            });
            e.register_double(0x0071_6660, move |_, _| Ret {
                st0: f64::from(f32::from_bits(value)),
                ..Ret::default()
            });
            e.register_double(0x0040_8840, |_, a| Ret {
                st0: f64::from(f32::from_bits(a[0]).abs()),
                ..Ret::default()
            });
            vec![manager]
        })
        .run()
        .assert_same();
}
