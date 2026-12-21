use engine_core::{
    entry,
    typed::diff::{Diff, Input},
    Ptr, Ret,
};
use engine_typed::{crt, interface::input_state as state};
#[test]
fn menu_open() {
    Diff::new(entry!(0x0070_ec00,state::menu_open()->u32))
        .inputs(&[Input::Of(&[
            0,
            4,
            0xff,
            0x8000_0000,
            0x3fc0_0000,
            0xc060_0000,
            0x7f80_1234,
            0x7f80_0000,
        ])])
        .setup(|e, c| {
            let value = c.word(0);
            e.map(0x011d_8000, 4096);
            e.mem.set_u32(0x011d_8950, value);
            vec![]
        })
        .run()
        .assert_same();
}
#[test]
fn wheel() {
    Diff::new(entry!(0x0070_ec70,state::wheel(Ptr)->i32))
        .family(&crt::CRT)
        .inputs(&[
            Input::Of(&[
                0,
                4,
                0xff,
                0x8000_0000,
                0x3fc0_0000,
                0xc060_0000,
                0x7f80_1234,
                0x7f80_0000,
            ]),
            Input::Of(&[0, 1]),
        ])
        .setup(|e, c| {
            let value = c.word(0);
            e.map(0x0127_0000, 4096);
            e.mem.set_u32(crt::SSE2_AVAILABLE, c.word(1));
            let manager = e.mem.alloc(0x48);
            e.mem.set_u32(manager + 0x44, value);
            vec![manager]
        })
        .run()
        .assert_same();
}
#[test]
fn cursor_scale() {
    Diff::new(entry!(0x0070_ecb0,state::cursor_scale()->f32))
        .goes_by_address(&[0x0070_6e20])
        .inputs(&[
            Input::Of(&[
                0,
                4,
                0xff,
                0x8000_0000,
                0x3fc0_0000,
                0xc060_0000,
                0x7f80_1234,
                0x7f80_0000,
            ]),
            Input::Of(&[0, 1, 2, 3]),
        ])
        .setup(|e, c| {
            let value = c.word(0);
            let height = f64::from(f32::from_bits(value));
            let screen = [0.0, 720.0, -0.0, f64::INFINITY][c.word(1) as usize];
            for (addr, st0) in [(0x0070_6e20, height), (0x0071_5da0, screen)] {
                e.register_double(addr, move |_, _| Ret {
                    st0,
                    ..Ret::default()
                });
            }
            vec![]
        })
        .run()
        .assert_same();
}
#[test]
fn console_flag() {
    Diff::new(entry!(0x0070_ecf0,state::console_flag(Ptr)->bool))
        .inputs(&[Input::Of(&[
            0,
            4,
            0xff,
            0x8000_0000,
            0x3fc0_0000,
            0xc060_0000,
            0x7f80_1234,
            0x7f80_0000,
        ])])
        .setup(|e, c| {
            let value = c.word(0);
            let manager = e.mem.alloc(0x150);
            e.mem.set_u32(manager + 0x14c, value);
            vec![manager]
        })
        .run()
        .assert_same();
}
#[test]
fn pending_flag() {
    Diff::new(entry!(0x0070_ed10,state::pending_flag()->u8))
        .inputs(&[Input::Of(&[
            0,
            4,
            0xff,
            0x8000_0000,
            0x3fc0_0000,
            0xc060_0000,
            0x7f80_1234,
            0x7f80_0000,
        ])])
        .setup(|e, c| {
            let value = c.word(0);
            e.map(0x011d_e000, 4096);
            e.mem.set_u8(0x011d_ea2f, value as u8);
            vec![]
        })
        .run()
        .assert_same();
}
#[test]
fn set_pending_flag() {
    Diff::new(entry!(0x0070_ed20, state::set_pending_flag(u8)))
        .inputs(&[Input::Of(&[
            0,
            4,
            0xff,
            0x8000_0000,
            0x3fc0_0000,
            0xc060_0000,
            0x7f80_1234,
            0x7f80_0000,
        ])])
        .setup(|e, c| {
            let value = c.word(0);
            e.map(0x011d_e000, 4096);
            e.mem.set_u32(0x011d_ea2c, 0x1234_5678);
            vec![value]
        })
        .run()
        .assert_same();
}
#[test]
fn stats_limb_mode() {
    Diff::new(entry!(0x0070_ed80,state::stats_limb_mode()->bool))
        .inputs(&[Input::Of(&[
            0,
            4,
            0xff,
            0x8000_0000,
            0x3fc0_0000,
            0xc060_0000,
            0x7f80_1234,
            0x7f80_0000,
        ])])
        .setup(|e, c| {
            let value = c.word(0);
            e.map(0x011d_a000, 4096);
            if value != 0 {
                let stats = e.mem.alloc(0x2a4);
                e.mem.set_u32(0x011d_ace0, stats);
                e.mem.set_u8(stats + 0x2a0, value as u8);
            }
            vec![]
        })
        .run()
        .assert_same();
}
#[test]
fn start_menu_class() {
    Diff::new(entry!(0x0070_ede0,state::start_menu_class()->u32))
        .run()
        .assert_same();
}
