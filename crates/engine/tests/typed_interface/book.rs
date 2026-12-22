use engine_core::{
    entry,
    typed::diff::{Diff, Input},
    Ptr, Ret,
};
use engine_typed::interface::book::{self, BookMenu};

fn word(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}
fn float(st0: f64) -> Ret {
    Ret {
        st0,
        ..Ret::default()
    }
}

#[test]
fn cursor_height_is_sampled_twice_before_truncation() {
    Diff::new(entry!(0x0073_b020,book::cursor_y(Ptr)->u64))
        .goes_by_address(&[0x00ec_62c0])
        .inputs(&[Input::Of(&[
            0,
            0x8000_0000,
            0x4370_0001,
            0xc3a0_0000,
            0x7fa0_1234,
        ])])
        .setup(|e, c| {
            let manager = e.mem.alloc(0x38);
            e.mem.set_u32(manager + 0x34, c.word(0));
            e.map(0x0101_1000, 0x1000);
            e.set_global(0x0101_1590, 2.0f64);
            e.mem.set_u32(manager, 0);
            e.register_double(0x0071_5da0, move |e, _| {
                let n = e.mem.u32(manager);
                e.mem.set_u32(manager, n + 1);
                // The exe rounds the height to a single when it stores it.
                float(f64::from(if n == 0 { 719.999_94_f32 } else { 721.5 }))
            });
            e.register_double(0x00ec_62c0, |_, a| Ret {
                eax: a[0],
                edx: a[1],
                ..Ret::default()
            });
            vec![manager]
        })
        .run()
        .assert_same();
}

#[test]
fn scroll_grab_and_drag_round_to_single_before_changing_lines() {
    Diff::new(entry!(
        0x0073_afd0,
        book::grab_scroll(Ptr<BookMenu>, i32, u32)
    ))
    .family_with_doubles(&engine_typed::interface::INTERFACE)
    .goes_by_address(&[
        0x004b_7210,
        0x00a0_1440,
        0x00ec_62c0,
        0x00a0_11b0,
        0x0070_0320,
    ])
    .inputs(SCROLL_FIXTURE_INPUTS)
    .setup(scroll_fixture)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0073_b050,
        book::drag_scroll(Ptr<BookMenu>, i32, u32)
    ))
    .family_with_doubles(&engine_typed::interface::INTERFACE)
    .goes_by_address(&[
        0x004b_7210,
        0x00a0_1440,
        0x00ec_62c0,
        0x00a0_11b0,
        0x0070_0320,
    ])
    .inputs(SCROLL_FIXTURE_INPUTS)
    .setup(scroll_fixture)
    .run()
    .assert_same();
}

const SCROLL_FIXTURE_INPUTS: &[Input] = &[
    Input::Of(&[11, 12]),
    Input::Of(&[0, 0x8000_0000, 0x3f80_0001, 0x7fc0_0001]),
];
fn scroll_fixture(e: &mut engine_core::Engine, c: &engine_core::typed::diff::Case) -> Vec<u32> {
    let menu = e.mem.alloc(0x3c);
    let manager = e.mem.alloc(0x38);
    e.mem.set_u32(menu + 0x28, 0x1111);
    e.mem.set_u32(menu + 0x2c, 0x2222);
    e.mem.set_u32(menu + 0x38, 0xc120_0000);
    e.mem.set_u32(manager + 0x34, 0x3fc0_0000);
    e.map(0x0101_1000, 0x1000);
    e.set_global(0x0101_1590, 2.0f64);
    let step = f64::from(f32::from_bits(c.word(1)));
    e.register_double(0x004b_7210, move |_, _| word(manager));
    e.register_double(0x0071_5da0, |_, _| float(719.25));
    e.register_double(0x00a0_1440, |_, _| float(360.000_000_04));
    e.register_double(0x00a0_11b0, move |_, _| float(step));
    e.register_double(0x00ec_62c0, |_, _| word(358));
    e.register_double(0x0070_0320, move |e, a| {
        e.mem.set_u32(menu + 0x28, a[0] + 1);
        word(0)
    });
    vec![menu, c.word(0), 0]
}

#[test]
fn wheel_pulses_page_or_scroll_traits_and_only_acts_on_change() {
    Diff::new(entry!(0x0073_b150, book::wheel(Ptr<BookMenu>, u32, u32)))
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(&[
            0x004b_7210,
            0x0070_ec70,
            0x00a0_1230,
            0x0071_57b0,
            0x00a0_11b0,
            0x00ec_62c0,
            0x0070_0320,
        ])
        .inputs(&[
            Input::Flag,
            Input::Of(&[0, 120, 0xffff_ff10]),
            Input::Of(&[0, 1, 2, 3]),
        ])
        .setup(|e, c| {
            let menu = e.mem.alloc(0x3c);
            let table = e.mem.alloc(0x18);
            e.mem.set_u32(menu, table);
            e.mem.set_u32(table + 0x14, 0x00ff_a100);
            e.mem.set_u32(menu + 4, 0x1234);
            e.mem.set_u32(menu + 0x28, 0x1111);
            e.mem.set_u32(menu + 0x2c, 0x2222);
            let page = c.word(0);
            let wheel = c.word(1);
            let mode = c.word(2);
            let changed = e.mem.alloc(4);
            e.mem.set_u32(changed, 0);
            let interface = e.mem.alloc(0x48);
            e.mem.set_f32(interface + 0x44, wheel as i32 as f32);
            e.register_double(0x004b_7210, move |_, _| word(interface));
            e.register_double(0x00a0_1230, move |_, _| word(page));
            e.register_double(0x00a0_11b0, move |e, a| {
                if a[1] == 0x100c {
                    return float(if mode == 2 { 0.0 } else { 7.0 });
                }
                if e.mem.u32(changed) == 0 {
                    return float(5.75);
                }
                float(match mode {
                    0 => 5.0,
                    1 => f64::NAN,
                    _ => 4.0,
                })
            });
            e.register_double(0x00ec_62c0, |_, a| {
                word(f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)) as i32 as u32)
            });
            e.register_double(0x0070_0320, move |e, _| {
                e.mem.set_u32(changed, 1);
                word(0)
            });
            for at in [0x00ff_a100, 0x0071_7280, 0x0071_57b0] {
                e.register_double(at, |_, _| word(0));
            }
            vec![menu, 0x1234, 0x5678]
        })
        .run()
        .assert_same();
}
#[test]
fn book_creation_validates_the_class_and_uses_the_book_after_population() {
    Diff::new(entry!(0x0073_ad50,book::create(u32,u32)->u32))
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(&[
            0x00a0_9030,
            0x004b_7210,
            0x00a0_1530,
            0x0058_6150,
            0x00a0_1b00,
            0x00a0_3c90,
            0x00ec_43fb,
            0x00a1_dc70,
            0x0073_af60,
            0x00a0_11b0,
            0x00a0_12d0,
            0x0073_b2f0,
            0x0040_9700,
            0x00a1_dc20,
        ])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6]), Input::Flag])
        .setup(|e, c| {
            let mode = c.word(0);
            let old = c.word(1);
            e.map(0x0107_0000, 0x1000);
            e.set_global(0x0107_04f0, 6006.0f64);
            e.set_global(0x0107_04e8, 102.0f64);
            let menu = e.mem.alloc(0x3c);
            let table = e.mem.alloc(0x38);
            let root = e.mem.alloc(16);
            e.mem.set_u32(menu, table);
            e.mem.set_u32(menu + 4, if mode == 1 { 0 } else { root });
            e.mem.set_u32(table, 0x00ff_a000);
            e.mem.set_u32(table + 0x34, 0x00ff_a010);
            e.register_double(0x00a0_9030, move |_, _| {
                word(if old == 0 { 0 } else { menu })
            });
            e.register_double(0x00ff_a010, move |e, _| {
                assert_eq!(e.mem.u32(menu + 0x34), 0xabcd);
                word(if mode <= 2 { 0x401 } else { 0x402 })
            });
            e.register_double(0x00a0_1530, |_, _| float(47.123_456_789));
            e.register_double(0x0058_6150, |_, _| word(0x1111));
            e.register_double(0x00a0_1b00, move |_, _| word(root));
            e.register_double(0x00a0_3c90, move |_, _| word(menu));
            e.register_double(0x00ec_43fb, |_, a| word(a[0]));
            e.register_double(0x0073_af60, move |_, _| word(u32::from(mode != 3)));
            e.register_double(0x00a0_11b0, move |_, _| {
                float(match mode {
                    4 => 6006.0,
                    5 => 102.0,
                    _ => f64::NAN,
                })
            });
            e.register_double(0x0073_b2f0, |e, a| {
                e.mem.set_u32(a[0] + 0x34, 0xbcde);
                word(0)
            });
            e.register_double(0x0040_9700, move |_, a| {
                assert_eq!(a[0], 0xbcde);
                word(mode & 1)
            });
            for at in [
                0x00ff_a000,
                0x004b_7210,
                0x00a1_dc70,
                0x005b_5e40,
                0x00a0_12d0,
                0x0071_7280,
                0x00a1_dc20,
            ] {
                e.register_double(at, |_, _| word(0));
            }
            vec![if mode == 0 { 0 } else { 0xabcd }, 0xabce]
        })
        .run()
        .assert_same();
}
