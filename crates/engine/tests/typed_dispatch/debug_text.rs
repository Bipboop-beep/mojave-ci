use super::ret;
use engine_core::{
    prelude::*,
    typed::diff::{Case, Diff, Input},
};
use engine_typed::dispatch::{debug_text, DISPATCH};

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
        .goes_by_address(&[0x0070_2fc0])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(visibility)
        .run()
        .assert_same();
    Diff::new(entry!(0x00a1_1840, debug_text::unlock_text()))
        .family(&DISPATCH)
        .goes_by_address(&[0x0070_2fc0])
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
        .family_with_doubles(&DISPATCH)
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
    .family_with_doubles(&DISPATCH)
    .goes_by_address(&[0x00ec_ddf1])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let mut args = columns(e, c);
        args.insert(1, 0xfeff_ffff);
        args
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x00a0_e5c0, debug_text::va_print_line(Ptr, i32, i32, u32, u32, u32) -> u32))
        .family_with_doubles(&DISPATCH)
        .goes_by_address(&[0x00ec_ddf1])
        .control_words(ROUNDING_BY_THREAD)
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

fn object(e: &mut Engine, kind: u32) -> u32 {
    let object = e.mem.alloc(32);
    let table = e.mem.alloc(0xec);
    e.mem.set_u32(object, table);
    e.mem.set_u32(table + 8, 0x0440_0008);
    e.mem.set_u32(table + 0xe8, 0x0440_00e8);
    e.mem.set_u32(object + 4, kind);
    object
}

fn billboard(e: &mut Engine, mode: u32) -> u32 {
    e.map(0x011f_4428, 8);
    e.map(0x011f_33d4, 8);
    e.register(0x0440_0008, |e, a| ret(e.mem.u32(a[0] + 4)));
    e.register(0x0440_00e8, |e, a| {
        e.mem.set_u32(a[0] + 8, a[1]);
        let list = e.mem.u32(a[0] + 16);
        let moved = e.mem.alloc(16);
        let items = e.mem.bytes(list, 16);
        e.mem.write(moved, &items);
        e.mem.set_u32(a[0] + 16, moved);
        e.mem.set_u16(a[0] + 20, 1);
        ret(0)
    });
    let derived = e.mem.alloc(8);
    e.mem.set_u32(derived + 4, 0x011f_33d4);
    let node = object(e, 0x011f_4428);
    let array = e.mem.alloc(16);
    e.mem.set_u32(node + 16, array);
    for (i, kind) in [(1, 0), (2, derived), (3, 0x011f_33d4)] {
        let extra = object(e, kind);
        e.mem.set_u32(extra + 12, 0x7755 + i);
        e.mem.set_u32(extra + 24, i);
        e.mem.set_u32(extra + 28, 0x3130 + i);
        e.mem.set_u32(array + 4 * i, extra);
    }
    if mode != 1 {
        e.mem.set_u16(node + 20, 4);
    }
    match mode {
        0 => 0,
        1 | 2 => node,
        3 => {
            let child = object(e, 0);
            e.mem.set_u32(child + 24, node);
            child
        }
        4 => object(e, 0),
        _ => {
            let child = object(e, 0);
            let parent = object(e, 0);
            e.mem.set_u32(child + 24, parent);
            child
        }
    }
}

#[test]
fn floating_text() {
    let heights = Input::Of(&[u32::MAX, 0, 1, 2, 3, 4]);
    Diff::new(entry!(0x00a1_1470, debug_text::attach_text(Ptr, u32, i32, f32) -> bool))
        .family_with_doubles(&DISPATCH)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5]),
            Input::Of(&[0, 1, 0x100]),
            Input::Of(&[0x3fa0_0000, 0xff80_1234]),
        ])
        .setup(|e, c| {
            let answer = c.word(1);
            let die = c.word(2);
            let expected = if die == 0xff80_1234 { 0xffc0_1234 } else { die };
            e.register_double(0x00a1_0c00, move |_, a| {
                assert_eq!(a[3], expected);
                ret(answer)
            });
            vec![billboard(e, c.word(0)), 0x321, 5, die]
        })
        .run()
        .assert_same();

    super::debug_queue::check(
        entry!(0x00a1_1470, debug_text::attach_text(Ptr, u32, i32, f32) -> bool),
    )
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4]),
        Input::Of(&[0x3fa0_0000, 0xff80_1234]),
    ])
    .setup(|e, c| {
        let (_, node) = super::debug_queue::floating_world(e);
        e.register(0x0440_0008, |e, a| ret(e.mem.u32(a[0] + 4)));
        let start = match c.word(0) {
            0 => 0,
            1 => node,
            2 => {
                let child = object(e, 0);
                e.mem.set_u32(child + 24, node);
                child
            }
            3 => object(e, 0),
            _ => {
                let child = object(e, 0);
                let parent = object(e, 0);
                e.mem.set_u32(child + 24, parent);
                child
            }
        };
        vec![start, super::debug_queue::put_text(e, "msg"), 5, c.word(1)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a1_1560, debug_text::detach_text(Ptr, i32)))
        .family(&DISPATCH)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5]), heights])
        .setup(|e, c| vec![billboard(e, c.word(0)), c.word(1)])
        .run()
        .assert_same();
    Diff::new(entry!(0x00a1_1640, debug_text::remove_billboards(Ptr, i32)))
        .family(&DISPATCH)
        .inputs(&[Input::Of(&[1, 2]), heights])
        .setup(|e, c| vec![billboard(e, c.word(0)), c.word(1)])
        .run()
        .assert_same();
    Diff::new(entry!(0x00a1_1740, debug_text::text_at_height(Ptr, u32, i32, Ptr) -> Ptr))
        .family(&DISPATCH)
        .inputs(&[Input::Of(&[0, 1, 2]), heights])
        .setup(|e, c| {
            let center = e.mem.alloc(4);
            e.mem.set_u32(center, 0x8888);
            vec![billboard(e, c.word(0)), 0x2233, c.word(1), center]
        })
        .run()
        .assert_same();
}

fn labels(e: &mut Engine) -> u32 {
    super::menu_maps::heap(e);
    e.map(0x0101_2054, 4);
    e.mem.set_f32(0x0101_2054, -1.0);
    e.map(0x0109_b220, 4);
    e.map(0x011f_4400, 4);
    e.mem.set_u32(0x011f_4400, 8);
    e.register(0x00fd_f1c0, |e, a| {
        let n = e.mem.u32(a[0]) + 1;
        e.mem.set_u32(a[0], n);
        ret(n)
    });
    e.register(0x00fd_f1c4, |e, a| {
        let n = e.mem.u32(a[0]) - 1;
        e.mem.set_u32(a[0], n);
        ret(n)
    });
    let label = e.mem.alloc(44);
    e.mem.write(label, &[0x6b; 44]);
    label
}

#[test]
fn label_storage() {
    Diff::new(entry!(0x00a1_1880, debug_text::init_debug_entry(Ptr) -> Ptr))
        .family(&DISPATCH)
        .family(&engine_typed::scene::SCENE)
        .family(&engine_typed::magic::MAGIC)
        .setup(|e, _| vec![labels(e)])
        .run()
        .assert_same();
    Diff::new(entry!(0x00a1_19d0, debug_text::destroy_debug_entry(Ptr)))
        .family(&DISPATCH)
        .family(&engine_typed::magic::MAGIC)
        .family(&engine_typed::draw_f::DRAW_F)
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag])
        .setup(|e, c| {
            let label = labels(e);
            let node = if c.word(0) == 0 {
                0
            } else {
                let node = e.mem.alloc(8);
                let table = e.mem.alloc(8);
                e.mem.set_u32(node, table);
                e.mem.set_u32(node + 4, c.word(0));
                e.mem.set_u32(table + 4, 0x0660_0004);
                e.register(0x0660_0004, |e, a| {
                    e.mem.set_u32(a[0], 0xdead);
                    ret(0)
                });
                node
            };
            e.mem.set_u32(label + 12, node);
            e.mem.set_u32(label + 16, 0);
            e.mem.set_u32(label + 20, 0);
            if c.word(1) != 0 {
                super::templates::text(e, label + 16);
            }
            vec![label]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a1_1a80, debug_text::init_text_extra(Ptr, Ptr, u32, i32, i32) -> Ptr))
        .family(&DISPATCH)
        .family(&engine_typed::nimain::NIMAIN)
        .family(&engine_typed::magic::MAGIC)
        .family(&engine_typed::forms::FORMS)
        .family(&engine_typed::crt::CRT)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let label = labels(e);
            e.register(0x00aa_3e40, |e, a| ret(e.mem.alloc(a[1])));
            let text = e.mem.alloc(6);
            e.mem.set_cstr(text, b"label");
            vec![label, 0x1234, text * c.word(0), 19, 0xffff_ffee]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a1_1b80, debug_text::delete_text_extra(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&engine_typed::crt::CRT)
        .family(&engine_typed::nimain::NIMAIN)
        .family(&engine_typed::magic::MAGIC)
        .family(&engine_typed::draw_f::DRAW_F)
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
        .setup(|e, c| {
            let label = labels(e);
            e.mem.set_u32(label + 8, 0);
            if c.word(1) != 0 {
                let name = e.mem.alloc(16);
                e.mem.set_u32(name, 2);
                e.mem.set_u32(label + 8, name + 8);
            }
            super::templates::text(e, label + 16);
            vec![label, c.word(0)]
        })
        .run()
        .assert_same();
}

const INSTANCE: u32 = 0x011f_33a8;

fn new_text(e: &mut Engine) -> u32 {
    labels(e);
    e.map(INSTANCE, 4);
    let tls = e.tls();
    e.mem.set_u32(tls + 0x2b4, 0x39);
    let base = e.mem.alloc(0x229c);
    e.mem.write(base, &[0x6b; 0x229c]);
    base
}

#[test]
fn construct_text() {
    Diff::new(entry!(0x00a0_d9e0, debug_text::instance(u8) -> Ptr))
        .family(&DISPATCH)
        .family(&engine_typed::scene::SCENE)
        .family(&engine_typed::magic::MAGIC)
        .family(&engine_typed::draw_f::DRAW_F)
        .family(&engine_typed::crt::CRT)
        .family(&engine_typed::archives::ARCHIVES)
        .inputs(&[Input::Of(&[0, 1, 0x100]), Input::Flag, Input::Flag])
        .setup(|e, c| {
            let base = new_text(e);
            if c.word(1) != 0 {
                e.mem.set_u32(INSTANCE, base);
            }
            let block = base * c.word(2);
            e.register_double(0x00aa_3e40, move |e, a| {
                let tls = e.tls();
                assert_eq!(e.mem.u32(tls + 0x2b4), 13);
                assert_eq!(a[1], 0x229c);
                ret(block)
            });
            vec![c.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a0_db40, debug_text::construct(Ptr) -> Ptr))
        .family(&DISPATCH)
        .family(&engine_typed::scene::SCENE)
        .family(&engine_typed::magic::MAGIC)
        .family(&engine_typed::draw_f::DRAW_F)
        .family(&engine_typed::crt::CRT)
        .family(&engine_typed::archives::ARCHIVES)
        .setup(|e, _| vec![new_text(e)])
        .run()
        .assert_same();
}

fn live_text(e: &mut Engine, c: &Case) -> u32 {
    visibility(e, c);
    let base = new_text(e);
    e.mem.write(base, &[0; 0x229c]);
    let owner = e.mem.alloc(0xa8);
    e.mem.set_u32(0x011d_8a80, owner);
    e.mem.set_u8(owner, 1);
    e.mem.set_u8(owner + 0x7c, c.word(0) as u8);
    let root = object(e, 0);
    e.mem.set_u32(owner + 0xa4, root);
    e.register(0x0440_00e8, |e, a| {
        e.mem.set_u32(a[1] + 24, 0);
        ret(1)
    });
    let populate = |e: &mut Engine, entry: u32, refs: u32| {
        let node = object(e, refs);
        e.mem.set_u32(node + 24, root);
        e.mem.write(entry, &[0x77; 12]);
        e.mem.set_u32(entry + 12, node);
        super::templates::text(e, entry + 16);
    };
    if c.word(1) != 0 {
        for i in [0, 31, 199] {
            populate(e, base + 4 + 44 * i, 2);
        }
        let list = super::templates::text_list(e, 3, |e, i| {
            let entry = e.mem.alloc(44);
            populate(e, entry, 2 + i);
            entry
        });
        let words = e.mem.bytes(list, 12);
        e.mem.write(base + 0x2264, &words);
    }
    base
}

#[test]
fn release_text() {
    Diff::new(entry!(0x00a0_dae0, debug_text::shutdown()))
        .family(&DISPATCH)
        .family(&engine_typed::scene::SCENE)
        .family(&engine_typed::magic::MAGIC)
        .family(&engine_typed::draw_f::DRAW_F)
        .family(&engine_typed::crt::CRT)
        .goes_by_address(&[0x0070_2fc0, 0x0070_6d10])
        .inputs(&[Input::Flag, Input::Flag, Input::Flag])
        .setup(|e, c| {
            let base = live_text(e, c);
            e.mem.set_u32(INSTANCE, base * c.word(2));
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a0_dcc0, debug_text::destroy(Ptr)))
        .family(&DISPATCH)
        .family(&engine_typed::scene::SCENE)
        .family(&engine_typed::magic::MAGIC)
        .family(&engine_typed::draw_f::DRAW_F)
        .family(&engine_typed::crt::CRT)
        .goes_by_address(&[0x0070_2fc0, 0x0070_6d10])
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, c| vec![live_text(e, c)])
        .run()
        .assert_same();
    Diff::new(entry!(0x00a0_de80, debug_text::clear_entries(Ptr)))
        .family(&DISPATCH)
        .family(&engine_typed::scene::SCENE)
        .family(&engine_typed::magic::MAGIC)
        .family(&engine_typed::draw_f::DRAW_F)
        .family(&engine_typed::crt::CRT)
        .goes_by_address(&[0x0070_2fc0, 0x0070_6d10])
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, c| vec![live_text(e, c)])
        .run()
        .assert_same();
}
