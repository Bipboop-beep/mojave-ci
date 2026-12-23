use super::{
    menu_maps::heap,
    ret,
    templates::{text, text_list},
};
use engine_core::{
    prelude::*,
    typed::{
        diff::{Case, Diff, Input},
        leaf,
    },
};
use engine_typed::{
    crt::CRT,
    dispatch::{font, DISPATCH},
    draw_f::DRAW_F,
    forms::FORMS,
    magic::MAGIC,
    scene::SCENE,
};

const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
const MANAGER: u32 = 0x011f_33f8;
const BYTE: Input = Input::Of(&[
    0, 1, 32, 33, 34, 39, 60, 61, 62, 123, 125, 127, 128, 144, 145, 146, 147, 148, 149, 255,
]);

#[test]
fn markup() {
    Diff::new(entry!(0x00a1_22b0, font::convert_quote(Ptr)))
        .family(&DISPATCH)
        .inputs(&[BYTE])
        .setup(|e, c| {
            let byte = e.mem.alloc(4);
            e.mem.set_u32(byte, 0xfeed_ae00 | c.word(0));
            vec![byte]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a1_6da0, font::character_type(Ptr,i8) -> u32))
        .family(&DISPATCH)
        .inputs(&[BYTE])
        .setup(|_, c| vec![0, c.word(0)])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00a1_6700,
        font::extract_field(u32, u32, Ptr, i32, u8)
    ))
    .family(&DISPATCH)
    .family(&MAGIC)
    .family(&CRT)
    .family(&DRAW_F)
    .family(&FORMS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, u32::MAX]), Input::Flag])
    .setup(|e, c| {
        heap(e);
        e.register(0x00aa_3e40, |e, a| ret(e.mem.alloc(a[1])));
        let out = e.mem.alloc(8);
        text(e, out);
        let source = e.mem.alloc(16);
        e.mem.set_cstr(source, b"abc|de||fg");
        vec![
            0,
            source,
            out,
            c.word(0),
            if c.word(1) == 0 { 124 } else { 44 },
        ]
    })
    .run()
    .assert_same();
}

fn files(e: &mut Engine, c: &Case) -> u32 {
    e.map(0, 0x1000);
    e.map(MANAGER, 128);
    let tls = e.tls();
    e.mem.set_u32(tls + 0x2b4, 41);
    let fail = c.word(0);
    e.register_double(0x00aa_3e40, move |e, a| {
        if a[1] == fail {
            return ret(0);
        }
        let block = e.mem.alloc(a[1]);
        e.mem.write(block, &vec![0x6b; a[1] as usize]);
        ret(block)
    });
    for i in 0..8 {
        let name = e.mem.alloc(8);
        e.mem.set_cstr(name, &[b'a' + i as u8, b'.', b'f']);
        e.mem.set_u32(0x011f_3418 + 12 * i, name);
    }
    let good = c.word(1);
    e.register_double(0x00a1_5320, move |e, a| {
        let tls = e.tls();
        assert_eq!(e.mem.u32(tls + 0x2b4), 12);
        if e.mem.u32(a[0] + 8) == good {
            let data = e.mem.alloc(8);
            e.mem.set_u32(a[0] + 56, data);
        }
        ret(0)
    });
    let manager = e.mem.alloc(36);
    e.mem.write(manager, &[0x6b; 36]);
    manager
}

#[test]
fn load_fonts() {
    Diff::new(entry!(0x00a1_b410, font::init_texture(Ptr)))
        .family_with_doubles(&DISPATCH)
        .setup(|e, _| {
            let slot = e.mem.alloc(4);
            e.mem.set_u32(slot, 0x1111);
            vec![slot]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a1_2020, font::construct(Ptr,i32,u32,u8) -> Ptr))
        .family_with_doubles(&DISPATCH)
        .family(&CRT)
        .inputs(&[
            Input::Of(&[0]),
            Input::Of(&[1]),
            Input::Of(&[0, 1, 2]),
            Input::Flag,
        ])
        .setup(|e, c| {
            files(e, c);
            let font = e.mem.alloc(84);
            e.mem.write(font, &[0x6b; 84]);
            let name = match c.word(2) {
                0 => 0,
                1 => e.mem.alloc(4),
                _ => e.mem.u32(0x011f_3418),
            };
            vec![font, 1, name, c.word(3)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a1_67c0, font::init_manager()))
        .family_with_doubles(&DISPATCH)
        .family(&CRT)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 36, 84]), Input::Of(&[0, 1, 8]), Input::Flag])
        .setup(|e, c| {
            let manager = files(e, c);
            e.mem.set_u32(MANAGER, manager * c.word(2));
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a1_68b0, font::construct_manager(Ptr) -> Ptr))
        .family_with_doubles(&DISPATCH)
        .family(&CRT)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 84]), Input::Of(&[0, 1, 8])])
        .setup(|e, c| vec![files(e, c)])
        .run()
        .assert_same();
}

fn resources(e: &mut Engine) {
    e.map(MANAGER, 12);
    let shared = e.mem.alloc(4);
    e.mem.set_u32(MANAGER + 4, shared);
    e.mem.set_u32(MANAGER + 8, 123);
    e.register(0x00aa_4060, |e, a| {
        if a[1] != 0 {
            e.mem.set_u32(a[1], 0xdefe_aced);
        }
        ret(0)
    });
    e.register(0x00fd_f1c4, |e, a| {
        let n = e.mem.u32(a[0]) - 1;
        e.mem.set_u32(a[0], n);
        ret(n)
    });
}

fn loaded(e: &mut Engine, count: u32) -> u32 {
    let font = e.mem.alloc(84);
    let file = e.mem.alloc(12);
    e.mem.set_u32(font + 4, file);
    text(e, font + 60);
    if count != 99 {
        let data = e.mem.alloc(8);
        e.mem.set_u32(data + 4, count);
        e.mem.set_u32(font + 56, data);
    }
    for i in [0, 2, 7] {
        let node = e.mem.alloc(8);
        e.mem.set_u32(node + 4, 3 + i);
        e.mem.set_u32(font + 12 + 4 * i, node);
    }
    font
}

fn manager(e: &mut Engine, c: &Case) -> u32 {
    resources(e);
    let manager = e.mem.alloc(36);
    if c.word(0) != 0 {
        for i in [0, 4, 7] {
            let font = loaded(e, i + 1);
            e.mem.set_u32(manager + 4 * i, font);
        }
    }
    manager
}

#[test]
fn retire_fonts() {
    let counts = Input::Of(&[99, u32::MAX, 0, 1, 3, 8]);
    Diff::new(entry!(0x00a1_2300, font::unload(Ptr)))
        .family(&DISPATCH)
        .family(&SCENE)
        .inputs(&[counts])
        .setup(|e, c| {
            resources(e);
            vec![loaded(e, c.word(0))]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a1_52d0, font::release(Ptr)))
        .family(&DISPATCH)
        .family(&SCENE)
        .inputs(&[counts, Input::Of(&[0, 1, 2, 65535])])
        .setup(|e, c| {
            resources(e);
            let font = loaded(e, c.word(0));
            e.mem.set_u32(font, 0x9999_0000 | c.word(1));
            vec![font]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a1_21e0, font::destroy(Ptr)))
        .family(&DISPATCH)
        .family(&SCENE)
        .family(&CRT)
        .family(&MAGIC)
        .family(&DRAW_F)
        .inputs(&[counts])
        .setup(|e, c| {
            resources(e);
            vec![loaded(e, c.word(0))]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a1_6d20, font::destroy_manager(Ptr)))
        .family(&DISPATCH)
        .family(&SCENE)
        .family(&CRT)
        .family(&MAGIC)
        .family(&DRAW_F)
        .inputs(&[Input::Flag])
        .setup(|e, c| vec![manager(e, c)])
        .run()
        .assert_same();
    Diff::new(entry!(0x00a1_6850, font::shutdown()))
        .family(&DISPATCH)
        .family(&SCENE)
        .family(&CRT)
        .family(&MAGIC)
        .family(&DRAW_F)
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, c| {
            let base = manager(e, c);
            e.mem.set_u32(MANAGER, base * c.word(1));
            vec![]
        })
        .run()
        .assert_same();
}

fn layout(e: &mut Engine, _: &Case) -> Vec<u32> {
    let glyph = e.mem.alloc(48);
    e.mem.set_u32(glyph + 24, 3);
    let object = e.mem.alloc(68);
    e.mem.write(object, &[0x6b; 68]);
    for address in [0x00a1_9c00, 0x00a1_9f70] {
        e.register(address, |e, a| {
            let child = e.mem.alloc(12);
            e.mem.set_u32(child + 8, a[1]);
            e.mem.set_u32(a[0], child);
            e.mem.set_u32(a[0] + 4, child);
            e.mem.set_u32(a[0] + 8, 1);
            ret(child)
        });
    }
    vec![object, 0x9876, glyph, 27, 321]
}

#[test]
fn pages() {
    Diff::new(entry!(0x00a1_bc70, font::init_page(Ptr,Ptr,u32,i32,i32) -> Ptr))
        .family_with_doubles(&DISPATCH)
        .setup(layout)
        .run()
        .assert_same();
    Diff::new(entry!(0x00a1_bd40, font::init_line(Ptr,Ptr,u32,i32,i32) -> Ptr))
        .family_with_doubles(&DISPATCH)
        .setup(layout)
        .run()
        .assert_same();
    Diff::new(entry!(0x00a1_8ff0, font::current_page(Ptr) -> u32))
        .family_with_doubles(&DISPATCH)
        .inputs(&[Input::Of(&[0, 1, 3]), Input::Of(&[0, 1, 2, 3, u32::MAX])])
        .setup(|e, c| {
            let doc = e.mem.alloc(24);
            let list = text_list(e, c.word(0), |_, i| 0xaa00 + i);
            let words = e.mem.bytes(list, 12);
            e.mem.write(doc, &words);
            e.mem.set_u32(doc + 20, c.word(1));
            vec![doc]
        })
        .run()
        .assert_same();
}

#[test]
fn defaults() {
    Diff::new(entry!(0x00a1_b3a0, font::line_padding(Ptr,i32) -> f32))
        .family_with_doubles(&DISPATCH)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 6, 7, 8]), Input::Flag])
        .setup(|e, c| {
            for (at, value) in [(0x0101_e570, 4.0), (0x0105_0c48, 6.0), (0x0101_62c0, 2.0)] {
                e.map(at, 4);
                e.mem.set_f32(
                    at,
                    if c.word(1) == 0 {
                        value
                    } else {
                        f32::from_bits(0x7f80_4321)
                    },
                );
            }
            vec![0, c.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a1_b770, font::reset_character(Ptr)))
        .family_with_doubles(&DISPATCH)
        .family(&MAGIC)
        .family(&DRAW_F)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            heap(e);
            e.map(0x0109_5260, 12);
            for (i, v) in [0.125, 0.5, 0.875].into_iter().enumerate() {
                e.mem.set_f32(0x0109_5260 + 4 * i as u32, v);
            }
            e.register(0x00a1_b7f0, |e, a| {
                e.mem.set_u8(a[0] + 4, a[1] as u8);
                ret(0)
            });
            let glyph = e.mem.alloc(48);
            e.mem.write(glyph, &[0x6b; 28]);
            if c.word(0) != 0 {
                text(e, glyph + 28);
            }
            vec![glyph]
        })
        .run()
        .assert_same();
}
