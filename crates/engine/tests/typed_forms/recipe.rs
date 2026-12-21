use engine as _;
use engine_core::{
    prelude::*,
    typed::{
        diff::{Diff, Input},
        leaf::LEAVES,
    },
};
use engine_typed::forms::{recipe, record_loaders};
#[test]
fn recipe_resolution_checks_categories_then_updates_both_lists() {
    Diff::new(entry!(0x005a_7e00, recipe::init_recipe(Ptr)))
        .family(&LEAVES)
        .goes_by_address(&[
            0x0040_13e0,
            0x0068_0a20,
            0x0043_0830,
            0x0048_4e60,
            0x0048_5d50,
            0x0048_39c0,
            0x00ec_43fb,
            0x005b_5e40,
            0x005a_8040,
            0x005a_8060,
            0x005a_8080,
            0x005d_43c0,
            0x006e_cd40,
            0x0048_4ab0,
        ])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Of(&[0, 1])])
        .setup(|e, c| {
            let mode = c.word(0);
            let recipe = e.mem.alloc(128);
            let table = e.mem.alloc(0x134);
            e.mem.set_u32(recipe, table);
            e.mem.set_u32(table + 0x130, 0xee000130);
            e.mem.set_u32(recipe + 12, 0x420);
            let data = recipe + 24;
            if mode != 1 {
                e.mem.set_u32(data + 8, 15);
                e.mem.set_u32(data + 12, 16)
            }
            if c.word(1) != 0 {
                for offset in [60, 68] {
                    let item = e.mem.alloc(8);
                    e.mem.set_u32(recipe + offset, item);
                    e.mem.set_u32(item + 4, offset);
                }
            }
            e.register_double(0x0040_13e0, move |_, _| (mode == 0).into_ret());
            e.register_double(0x0043_0830, move |_, _| data.into_ret());
            e.register_double(0x0048_4e60, |_, _| 0x100u32.into_ret());
            e.register_double(0x0048_5d50, |e, a| {
                e.mem.set_u32(a[0], e.mem.u32(a[0]) + a[1]);
                Ret::default()
            });
            e.register_double(0x0048_39c0, |_, a| (a[0] + 0x1000).into_ret());
            e.register_double(0x00ec_43fb, move |_, a| {
                if mode == 2 || mode == 3 && a[0] & 1 != 0 {
                    0
                } else {
                    a[0]
                }
                .into_ret()
            });
            e.register_double(0xee000130, |_, _| 0x4200u32.into_ret());
            e.register_double(0x005a_8080, |_, a| (a[0] + 60).into_ret());
            e.register_double(0x005d_43c0, |_, a| (a[0] + 68).into_ret());
            e.register_double(0x006e_cd40, |e, a| {
                e.mem.set_u32(a[0] + 4, a[1]);
                Ret::default()
            });
            for addr in [
                0x0068_0a20,
                0x005b_5e40,
                0x005a_8040,
                0x005a_8060,
                0x0048_4ab0,
            ] {
                e.register_double(addr, |_, _| Ret::default());
            }
            vec![recipe]
        })
        .run()
        .assert_same();
}
#[test]
fn reputation_size_wraps_at_the_word_boundary() {
    Diff::new(entry!(0x0061_65f0,record_loaders::reputation_size(Ptr,u32)->u16))
        .goes_by_address(&[0x0048_4bf0])
        .inputs(&[Input::Of(&[0, 1, 65527, 65528, u32::MAX])])
        .setup(|e, c| {
            e.register_double(0x0048_4bf0, |_, a| a[1].into_ret());
            vec![0x4000, c.word(0)]
        })
        .run()
        .assert_same();
}
#[test]
fn title_uses_signed_level_bytes_and_preserves_frame_before_table() {
    Diff::new(entry!(0x0061_6710,record_loaders::reputation_title(Ptr)->u32))
        .goes_by_address(&[0x0061_6950, 0x0040_3df0])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 0xfe]), Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            let levels = [c.word(1), c.word(0)];
            e.register_double(0x0061_6950, move |_, a| {
                (0x100 | levels[a[1] as usize]).into_ret()
            });
            e.register_double(0x0040_3df0, |_, a| a[0].into_ret());
            vec![0x1234]
        })
        .run()
        .assert_same();
}
