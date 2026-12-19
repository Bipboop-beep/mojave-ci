use super::ret;
use engine_core::{
    prelude::*,
    typed::diff::{Case, Diff, Input},
};
use engine_typed::{
    dispatch::{debug_text, DISPATCH},
    interface::INTERFACE,
};

const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];

fn visibility(e: &mut Engine, c: &Case) -> Vec<u32> {
    e.map(0x011d_8a80, 4);
    let manager = e.mem.alloc(128);
    if c.word(0) != 0 {
        e.mem.set_u32(0x011d_8a80, manager);
    }
    e.mem.set_u8(manager, u8::from(c.word(0) > 1));
    e.mem.set_u8(manager + 0x7c, u8::from(c.word(0) == 3));
    e.register(0x00fd_f05c, |_, a| {
        assert_eq!(a[0], 0x011f_33dc);
        ret(1)
    });
    e.register(0x00fd_f100, |_, a| {
        assert_eq!(a[0], 0x011f_33dc);
        ret(2)
    });
    vec![]
}

#[test]
fn visible_lock() {
    Diff::new(entry!(0x00a1_1820, debug_text::lock_text()))
        .family(&DISPATCH)
        .family(&INTERFACE)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(visibility)
        .run()
        .assert_same();
    Diff::new(entry!(0x00a1_1840, debug_text::unlock_text()))
        .family(&DISPATCH)
        .family(&INTERFACE)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(visibility)
        .run()
        .assert_same();
}

fn columns(e: &mut Engine, c: &Case) -> Vec<u32> {
    let object = e.mem.alloc(0x229c);
    for i in 0..6 {
        e.mem.set_u32(object + 0x2284 + 4 * i, 0x0100_0001 + 3 * i);
    }
    e.mem.set_u32(object + 0x2280, 17);
    e.map(0x0101_2054, 4);
    e.mem.set_f32(0x0101_2054, -1.0);
    let format = e.mem.alloc(4);
    e.mem.set_cstr(format, b"%x");
    let list = e.mem.alloc(4);
    e.mem.set_u32(list, 0x1234);
    e.register(0x00ec_ddf1, |e, a| {
        assert_eq!(a[1], 200);
        e.mem.set_cstr(a[0], b"1234");
        ret(4)
    });
    e.register(0x00a0_f8b0, |e, a| {
        for i in 0..3 {
            e.mem.set_u32(a[0] + 0x2284 + 4 * i, 61 + i);
        }
        e.mem.set_u32(a[0] + 0x2280, 11);
        ret(0x7631_aaa5)
    });
    vec![object, c.word(0), 2, format, list, 0x123456]
}

#[test]
fn column_positions() {
    Diff::new(entry!(0x00a0_e430, debug_text::skip_lines(Ptr, i32, i32)))
        .family(&DISPATCH)
        .inputs(&[
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 2, u32::MAX, 0x4000_0000]),
        ])
        .setup(|e, c| {
            let object = columns(e, c)[0];
            vec![object, c.word(0), c.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00a0_e4f0, debug_text::va_print_x(Ptr, i32, i32, i32, u32, u32, u32) -> u32),
    )
    .family(&DISPATCH)
    .goes_by_address(&[0x00ec_ddf1])
    .control_words(&ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let mut args = columns(e, c);
        args.insert(1, 0xfeff_ffff);
        args
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x00a0_e5c0, debug_text::va_print_line(Ptr, i32, i32, u32, u32, u32) -> u32))
        .family(&DISPATCH)
        .goes_by_address(&[0x00ec_ddf1])
        .control_words(&ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(columns)
        .run()
        .assert_same();
}

fn variadic(fixed: u32) -> impl Fn(&mut Engine, &Case) -> Vec<u32> {
    move |e, c| {
        let object = e.mem.alloc(16);
        let table = e.mem.alloc(28);
        e.mem.set_u32(object, table);
        e.mem.set_u32(table + 16, 0x0650_0010);
        e.mem.set_u32(table + 24, 0x0650_0018);
        let extra = c.word(0);
        for (slot, index) in [(0x0650_0010, 5), (0x0650_0018, 4)] {
            e.register_double(slot, move |e, a| {
                for i in 0..extra {
                    e.mem.set_u32(a[0] + 4 + i * 4, e.mem.u32(a[index] + 4 * i));
                }
                ret(0x1234_5500 + slot)
            });
        }
        let mut words = vec![object];
        words.extend((1..fixed + extra).map(|i| 0x8100_0000 + i * 11));
        words
    }
}

#[test]
fn print_arguments() {
    Diff::new((0x00a0_e470, debug_text::print_x as AbiFn))
        .family(&DISPATCH)
        .inputs(&[Input::Of(&[0, 1, 3])])
        .setup(variadic(3))
        .run()
        .assert_same();
    Diff::new((0x00a0_e4b0, debug_text::print_column_x as AbiFn))
        .family(&DISPATCH)
        .inputs(&[Input::Of(&[0, 1, 3])])
        .setup(variadic(5))
        .run()
        .assert_same();
    Diff::new((0x00a0_e580, debug_text::print_line as AbiFn))
        .family(&DISPATCH)
        .inputs(&[Input::Of(&[0, 1, 3])])
        .setup(variadic(4))
        .run()
        .assert_same();
    Diff::new((0x00a0_e690, debug_text::print_color_x as AbiFn))
        .family(&DISPATCH)
        .inputs(&[Input::Of(&[0, 1, 3])])
        .setup(variadic(4))
        .run()
        .assert_same();
    Diff::new((0x00a0_e6d0, debug_text::print_color_column_x as AbiFn))
        .family(&DISPATCH)
        .inputs(&[Input::Of(&[0, 1, 3])])
        .setup(variadic(6))
        .run()
        .assert_same();
    Diff::new((0x00a0_e710, debug_text::print_color_line as AbiFn))
        .family(&DISPATCH)
        .inputs(&[Input::Of(&[0, 1, 3])])
        .setup(variadic(5))
        .run()
        .assert_same();
}
