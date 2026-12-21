use engine as _;
use engine_core::{
    prelude::*,
    typed::{
        diff::{Diff, Input},
        leaf::LEAVES,
    },
};
use engine_typed::forms::save_created;
#[test]
fn enchantments_precede_owners_and_missing_enchantments_are_omitted() {
    Diff::new(entry!(0x0086_1820, save_created::write_created(Ptr, Ptr)))
        .family(&LEAVES)
        .goes_by_address(&[
            0x0048_39c0,
            0x00ec_43fb,
            0x0046_9860,
            0x0085_7b50,
            0x005b_5e40,
            0x0047_3080,
            0x0047_3070,
            0x0040_1170,
            0x0085_5a20,
            0x0048_5b30,
        ])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Of(&[0, 1])])
        .setup(|e, c| {
            let mode = c.word(0);
            let game = e.mem.alloc(128);
            let file = e.mem.alloc(256);
            let table = e.mem.alloc(48);
            let forms = e.mem.alloc(160);
            let handler = e.mem.alloc(16);
            e.map(0x011c_3000, 4096);
            e.mem.set_u32(0x011c_3f2c, handler);
            e.mem.set_u32(game + 68, c.word(1));
            e.mem.set_u32(table + 44, 0xee00002c);
            let mut node = game + 44;
            for i in 0..5 {
                let form = forms + 32 * i;
                e.mem.set_u32(form, table);
                e.mem.set_u32(form + 12, 0xff000011 + i);
                if i < 4 {
                    let next = if i < 3 { e.mem.alloc(8) } else { 0 };
                    e.mem.set_u32(node, i + 1);
                    e.mem.set_u32(node + 4, next);
                    node = next;
                }
            }
            e.mem.set_u32(forms + 4, forms + 128);
            e.register_double(0x0048_39c0, move |_, a| {
                if mode == 0 || a[0] == 4 {
                    0
                } else {
                    forms + 32 * (a[0] - 1)
                }
                .into_ret()
            });
            e.register_double(0x00ec_43fb, move |_, a| {
                let index = (a[0] - forms) / 32;
                let hit = match a[3] {
                    0x0118_3108 => index == 0 && mode != 4,
                    0x0118_3060 => index == 1,
                    0x0118_39b4 => index == 0 || (index == 1 && mode == 2),
                    _ => false,
                };
                if hit { a[0] } else { 0 }.into_ret()
            });
            e.register_double(0x0046_9860, move |_, _| (mode != 3).into_ret());
            e.register_double(0xee00002c, move |e, a| {
                e.mem.set_u32(handler, a[0]);
                Ret::default()
            });
            e.register_double(0x0047_3080, |_, _| 4u32.into_ret());
            e.register_double(0x0047_3070, move |_, _| handler.into_ret());
            e.register_double(0x0085_7b50, |e, a| {
                let cursor = e.mem.u32(a[1]);
                let word = e.mem.u32(a[2]);
                e.mem.set_u32(a[1] + 4 + cursor, word);
                e.mem.set_u32(a[1], cursor + a[3]);
                a[3].into_ret()
            });
            e.register_double(0x0040_1170, |_, _| 0x123u32.into_ret());
            e.register_double(0x0085_5a20, move |e, a| {
                let cursor = e.mem.u32(file + 64);
                let header = e.mem.bytes(a[1], 12);
                e.mem.write(file + 68 + cursor, &header);
                e.mem.set_u32(file + 64, cursor + 12);
                Ret::default()
            });
            for addr in [0x005b_5e40, 0x0048_5b30] {
                e.register_double(addr, |_, _| Ret::default());
            }
            vec![game, file]
        })
        .run()
        .assert_same();
}
