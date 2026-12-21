use engine_core::{
    entry,
    typed::diff::{Case, Diff, Input},
    Engine, Ptr, Ret,
};
use engine_typed::interface::page_selection as pages;
fn page_args(e: &mut Engine, c: &Case) -> Vec<u32> {
    let manager = e.mem.alloc(0x20);
    e.mem.write(manager, &[0x55; 32]);
    let tile = e.mem.alloc(8);
    let menu = e.mem.alloc(0x40);
    let mode = c.word(0);
    e.register_double(0x00a0_9030, move |_, _| Ret {
        eax: if mode == 0 { 0 } else { tile },
        ..Ret::default()
    });
    e.register_double(0x00a0_3c90, move |_, _| Ret {
        eax: if mode == 1 { 0 } else { menu },
        ..Ret::default()
    });
    for addr in [0x007d_ff40, 0x0070_6a40, 0x0070_69f0] {
        e.register_double(addr, |_, _| Ret::default());
    }
    vec![manager, c.word(1)]
}
#[test]
fn select_stats() {
    Diff::new(entry!(0x0070_b790, pages::select_stats(Ptr, u8)))
        .goes_by_address(&[
            0x00a0_9030,
            0x00a0_3c90,
            0x0070_b7f0,
            0x007d_ff40,
            0x0070_6a40,
            0x0070_69f0,
        ])
        .inputs(&[
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 1, 0x7f, 0x80, 0xff, u32::MAX]),
        ])
        .setup(page_args)
        .run()
        .assert_same();
}
#[test]
fn apply_stats() {
    Diff::new(entry!(0x0070_b7f0, pages::apply_stats(Ptr, u8)))
        .goes_by_address(&[
            0x00a0_9030,
            0x00a0_3c90,
            0x0070_b7f0,
            0x007d_ff40,
            0x0070_6a40,
            0x0070_69f0,
        ])
        .inputs(&[
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 1, 0x7f, 0x80, 0xff, u32::MAX]),
        ])
        .setup(page_args)
        .run()
        .assert_same();
}
#[test]
fn select_inventory() {
    Diff::new(entry!(0x0070_b810, pages::select_inventory(Ptr, u8)))
        .goes_by_address(&[
            0x00a0_9030,
            0x00a0_3c90,
            0x0070_b7f0,
            0x007d_ff40,
            0x0070_6a40,
            0x0070_69f0,
        ])
        .inputs(&[
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 1, 0x7f, 0x80, 0xff, u32::MAX]),
        ])
        .setup(page_args)
        .run()
        .assert_same();
}
#[test]
fn select_map() {
    Diff::new(entry!(0x0070_b870, pages::select_map(Ptr, u8)))
        .goes_by_address(&[
            0x00a0_9030,
            0x00a0_3c90,
            0x0070_b7f0,
            0x007d_ff40,
            0x0070_6a40,
            0x0070_69f0,
        ])
        .inputs(&[
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 1, 0x7f, 0x80, 0xff, u32::MAX]),
        ])
        .setup(page_args)
        .run()
        .assert_same();
}
#[test]
fn discard_menu_id() {
    Diff::new(entry!(0x0070_b8d0, pages::discard_menu_id(Ptr, u32)))
        .goes_by_address(&[
            0x00a0_9030,
            0x00a0_3c90,
            0x0070_b7f0,
            0x007d_ff40,
            0x0070_6a40,
            0x0070_69f0,
        ])
        .inputs(&[
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 1, 0x7f, 0x80, 0xff, u32::MAX]),
        ])
        .setup(page_args)
        .run()
        .assert_same();
}
