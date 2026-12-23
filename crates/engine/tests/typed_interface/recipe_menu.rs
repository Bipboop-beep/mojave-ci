use engine_core::{
    entry,
    typed::diff::{Diff, Input, ROUNDING_BY_THREAD},
    Ret,
};
use engine_typed::interface::recipemenu;

fn answer(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

/// `RecipeMenu::Create` with a menu file that gives a menu of its class: the lists, the texts and the lowered tiles
/// belong to the menu it read, while another menu (the repair menu) is open with tiles of its own.
#[test]
fn recipe_menu_create_fills_the_menu_it_read() {
    const CLASS: u32 = 0x435;
    const CRAFTER: u32 = 0x4141_0000;
    const CATEGORY: u32 = 0x4242_0000;
    Diff::new(entry!(0x0072_6ff0, recipemenu::recipe_menu_create(u32, u32) -> u32))
        .inputs(&[
            // The stacking type: neither, the first, the second, unordered.
            Input::Of(&[0, 1, 2, 3]),
            // All tiles found; the tutorial was shown; the form found is a message.
            Input::Flag,
            Input::Flag,
            Input::Flag,
            // The menu's class: a menu of another class is deleted.
            Input::Of(&[CLASS, CLASS - 1]),
        ])
        .control_words(&ROUNDING_BY_THREAD)
        .setup(|e, c| {
            for page in [0x0102_f000, 0x0107_0000, 0x011d_8000, 0x011d_a000] {
                e.map(page, 0x1000);
            }
            e.mem.set_f64(0x0102_fc70, 20.0);
            e.mem.set_f64(0x0107_04e8, 102.0);
            e.mem.set_f64(0x0107_04f0, 6006.0);
            let menu = e.mem.alloc(0x120);
            let repair = e.mem.alloc(0x120);
            for at in (0..0x120).step_by(4) {
                e.mem.set_u32(menu + at, 0x5100_0000 + at);
                e.mem.set_u32(repair + at, 0x5200_0000 + at);
            }
            let vtable = e.mem.alloc(0x40);
            e.mem.set_u32(menu, vtable);
            e.mem.set_u32(vtable, 0x7d00_0000);
            e.mem.set_u32(vtable + 0x34, 0x7d00_0034);
            e.set_global(0x011d_a75c, repair);
            let (stacking, found, shown, message) = (c.word(0), c.word(1), c.word(2), c.word(3));
            let class = c.word(4);
            e.register_double(0x7d00_0000, |_, _| answer(0));
            e.register_double(0x7d00_0034, move |_, _| answer(class));
            e.register_double(0x004b_7210, |_, _| answer(0x6100_0000));
            e.register_double(0x0072_73e0, |_, _| answer(CLASS));
            e.register_double(0x0058_6150, |_, _| answer(0x6200_0000));
            e.register_double(0x00a0_1b00, |_, _| answer(0x6300_0000));
            e.register_double(0x00a0_3c90, move |_, _| answer(menu));
            e.register_double(0x0072_73f0, move |_, _| answer(found));
            e.register_double(0x00a0_11b0, move |_, a| Ret {
                st0: match a[1] {
                    0xfa7 => [1.0, 6006.0, 102.0, f64::NAN][stacking as usize],
                    _ => f64::from(0.1 + (a[0] & 0xff) as f32),
                },
                ..Ret::default()
            });
            e.register_double(0x00a0_1530, |_, _| Ret {
                st0: f64::from(1.0f32 / 3.0),
                ..Ret::default()
            });
            e.register_double(0x0040_3df0, |_, a| answer(a[0] ^ 0x7000_0000));
            e.register_double(0x0071_8840, move |_, _| answer(shown));
            e.register_double(0x0048_3a00, |_, _| answer(0x6400_0000));
            e.register_double(0x00ec_43fb, move |_, _| answer(message * 0x6500_0000));
            e.register_double(0x007e_8890, |_, _| answer(1));
            for at in [
                0x00a0_9030,
                0x005b_5e40,
                0x00a1_dc70,
                0x00a0_12d0,
                0x0076_3ff0,
                0x0075_a0d0,
                0x00a0_1350,
                0x0071_7280,
                0x0071_85e0,
                0x00a1_dc20,
                0x0072_7680,
            ] {
                e.register_double(at, |_, _| answer(0));
            }
            vec![CRAFTER, CATEGORY]
        })
        .run()
        .assert_same();
}
