use engine as _;
use engine_core::{
    prelude::*,
    typed::{
        diff::{Diff, Input},
        leaf::LEAVES,
    },
};
use engine_typed::forms::save_report;

#[test]
fn report_groups_packed_headers_skips_nulls_and_includes_extra_sizes() {
    const CALLS: &[u32] = &[
        0x0040_6d30,
        0x0040_6d50,
        0x0045_6a20,
        0x00af_f0b0,
        0x00b0_0900,
        0x00b0_0950,
        0x0085_62c0,
        0x0040_6d00,
        0x0085_6300,
        0x004b_9ba0,
        0x0086_3bc0,
        0x0048_39c0,
        0x0085_b320,
        0x00ec_43fb,
        0x0055_d520,
        0x0040_8da0,
        0x0040_8b20,
    ];
    Diff::new(entry!(0x0085_5ba0, save_report::print_stats(Ptr, Ptr)))
        .family(&LEAVES)
        .goes_by_address(CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, c| {
            let mode = c.word(0);
            e.map(0x011d_e000, 0x1000);
            e.mem.set_u32(0x011d_e45c, 0x7777);
            e.map(0x0118_7000, 0x1000);
            e.mem.set_u32(0x0118_7004 + 12 * 42, 0x8899);
            let stats = e.mem.alloc(8);
            let form = e.mem.alloc(4);
            let table = e.mem.alloc(0x134);
            e.mem.set_u32(form, table);
            e.mem.set_u32(table + 0x130, 0x00ff_a000);
            e.register_double(0x00ff_a000, |_, _| 0x5555u32.into_ret());
            let list = e.mem.alloc(24);
            for i in 0..3 {
                let item = e.mem.alloc(12);
                e.mem.set_u32(item, 0xff00_0034 + i);
                e.mem.set_u8(item + 4, 42);
                e.mem.set_u32(item + 5, 0xaabb_ccdd);
                e.mem.set_u8(item + 9, 0x34);
                e.mem.set_u16(item + 10, if i == 0 { 65535 } else { 3 });
                e.mem.set_u32(list + 8 * i, if i == 1 { 0 } else { item });
                e.mem
                    .set_u32(list + 8 * i + 4, if i == 2 { 0 } else { list + 8 * i + 8 });
            }
            e.mem.set_u32(stats, list);
            e.mem.set_u32(stats + 4, if mode > 2 { list } else { 0 });
            for &addr in CALLS {
                e.register_double(addr, |_, _| Ret::default());
            }
            e.register_double(0x0045_6a20, move |_, _| (mode != 1).into_ret());
            e.register_double(0x00b0_0900, move |e, a| {
                e.mem.set_u32(a[0], u32::from(mode == 0));
                Ret::default()
            });
            e.register_double(0x0085_62c0, |e, a| {
                e.mem.set_u32(a[0], 0);
                e.mem.set_u32(a[0] + 4, 0);
                e.mem.set_u32(a[0] + 8, 0xffff);
                a[0].into_ret()
            });
            e.register_double(0x004b_9ba0, move |_, _| {
                if mode < 2 { 0u32 } else { 3 }.into_ret()
            });
            e.register_double(0x0086_3bc0, |e, a| {
                let pos = e.mem.u32(a[1]) - 1;
                e.mem.set_u32(a[1], pos);
                e.mem.set_u8(a[2], [0, 0x79, 42][pos as usize]);
                e.mem.set_u32(a[3], if pos == 1 { 0 } else { a[0] });
                Ret::default()
            });
            e.register_double(0x0048_39c0, move |_, _| {
                if mode == 2 { 0 } else { form }.into_ret()
            });
            e.register_double(0x00ec_43fb, move |_, a| {
                if mode == 4 || mode == 5 && a[3] == 0x0118_3158 {
                    form
                } else {
                    0
                }
                .into_ret()
            });
            e.register_double(0x0055_d520, |_, _| 0x1111u32.into_ret());
            e.register_double(0x0040_8da0, |_, _| 0x2222u32.into_ret());
            e.register_double(0x0040_8b20, |_, _| 1u32.into_ret());
            vec![stats, 0x9999]
        })
        .run()
        .assert_same();
}
