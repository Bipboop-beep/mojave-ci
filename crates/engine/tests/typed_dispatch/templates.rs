use super::{menu_maps::heap, ret};
use engine_core::{
    prelude::*,
    typed::{
        diff::{Case, Diff, Input},
        leaf,
    },
};
use engine_typed::{
    crt::CRT,
    dispatch::{templates, tile, DISPATCH},
    draw_f::DRAW_F,
    game_update::GAME_UPDATE,
    magic::MAGIC,
    shader::SHADER,
};

const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];

pub(super) fn text(e: &mut Engine, slot: u32) {
    let buffer = e.mem.alloc(8);
    e.mem.write(buffer, b"item\0");
    e.mem.set_u32(slot, buffer);
    e.mem.set_u16(slot + 4, 4);
    e.mem.set_u16(slot + 6, 7);
}

fn item(e: &mut Engine) -> u32 {
    let item = e.mem.alloc(24);
    e.mem.set_u32(item, 0x6666);
    text(e, item + 8);
    item
}

fn pool(e: &mut Engine, count: u32) {
    heap(e);
    e.map(0x011f_3000, 0x1000);
    e.mem.set_u32(0x011f_32dc, count);
    for index in 0..count {
        let pointer = if index == 1 { 0 } else { item(e) };
        e.mem.set_u32(0x011f_329c + index * 4, pointer);
    }
}

fn reference(e: &mut Engine, c: &Case) -> Vec<u32> {
    let action = e.mem.alloc(16);
    if c.word(0) != 0 {
        let value = e.mem.alloc(20);
        e.mem.set_u32(value + 8, c.word(1));
        e.mem.set_u32(action + 12, value);
    }
    vec![action]
}

#[test]
fn operands() {
    Diff::new(entry!(0x00a0_c000, tile::literal_float(Ptr) -> f32))
        .family(&DISPATCH)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[
            0,
            0x8000_0000,
            0x3f80_0001,
            0x7f80_0031,
            0xc182_0000,
        ])])
        .setup(|e, c| {
            let a = e.mem.alloc(16);
            e.mem.set_u32(a + 12, c.word(0));
            vec![a]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a0_c020, tile::referenced_float(Ptr) -> f32))
        .family(&DISPATCH)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[
            Input::Flag,
            Input::Of(&[0, 0x8000_0000, 0x3f80_0001, 0x7f80_0031, 0xc182_0000]),
        ])
        .setup(reference)
        .run()
        .assert_same();
    Diff::new(entry!(0x00a0_c060, tile::referenced_trait(Ptr) -> Ptr))
        .family(&DISPATCH)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[
            Input::Flag,
            Input::Of(&[0, 0x8000_0000, 0x3f80_0001, 0x7f80_0031, 0xc182_0000]),
        ])
        .setup(reference)
        .run()
        .assert_same();
}

#[test]
fn item_pool() {
    Diff::new(entry!(0x00a0_b8d0, templates::recycle_item(Ptr)))
        .family(&DISPATCH)
        .family(&MAGIC)
        .family(&DRAW_F)
        .inputs(&[Input::Of(&[0, 9, 10]), Input::Flag])
        .setup(|e, c| {
            pool(e, c.word(0));
            vec![if c.word(1) != 0 { item(e) } else { 0 }]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a0_ba50, templates::drain_items()))
        .family(&DISPATCH)
        .family(&MAGIC)
        .family(&DRAW_F)
        .inputs(&[Input::Of(&[0, 1, 3, 10])])
        .setup(|e, c| {
            pool(e, c.word(0));
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn atlas() {
    Diff::new(entry!(0x00a0_bb50, templates::clear_atlas_entry(Ptr)))
        .family(&DISPATCH)
        .family(&MAGIC)
        .family(&DRAW_F)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            heap(e);
            let entry = e.mem.alloc(40);
            for offset in [0, 8, 16] {
                if c.word(0) != 0 || offset != 8 {
                    text(e, entry + offset);
                }
            }
            vec![entry]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a0_beb0, templates::init_atlas_entry(Ptr) -> Ptr))
        .family(&DISPATCH)
        .control_words(ROUNDING_BY_THREAD)
        .setup(|e, _| {
            let entry = e.mem.alloc(40);
            e.mem.write(entry, &[0x6b; 40]);
            vec![entry]
        })
        .run()
        .assert_same();
}

#[test]
fn names() {
    Diff::new(entry!(0x00a0_bb00, templates::is_user_name(Ptr) -> bool))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, c| {
            e.map(0x0109_3f80, 4);
            e.mem.write(0x0109_3f80, b"&_");
            if c.word(0) == 0 {
                return vec![0];
            }
            let name = e.mem.alloc(8);
            let cases: &[&[u8]] = &[b"", b"", b"_alpha", b"&_beta", b"&name", b"name"];
            e.mem.set_cstr(name, cases[c.word(0) as usize]);
            vec![name]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a0_baf0, templates::finish_tile_update(Ptr)))
        .family(&DISPATCH)
        .setup(|e, _| {
            e.register(0x00fd_f100, |_, _| ret(0));
            vec![e.mem.alloc(0x38)]
        })
        .run()
        .assert_same();
}

fn storage(e: &mut Engine, c: &Case) -> u32 {
    heap(e);
    let xml = e.mem.alloc(8);
    e.mem.set_u32(xml, 0x32);
    if c.word(0) != 0 {
        let bytes = e.mem.alloc(0x32);
        e.mem.set_u32(xml + 4, bytes);
    }
    xml
}

#[test]
fn xml_storage() {
    Diff::new(entry!(0x00a0_be70, templates::destroy_xml(Ptr)))
        .family(&DISPATCH)
        .inputs(&[Input::Flag])
        .setup(|e, c| vec![storage(e, c)])
        .run()
        .assert_same();
    Diff::new(entry!(0x00a0_be10, templates::delete_xml(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .inputs(&[Input::Flag, Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| vec![storage(e, c), c.word(1)])
        .run()
        .assert_same();
}

const EMPTY: u32 = 0x0109_b220;
fn strings(e: &mut Engine) {
    heap(e);
    e.map(EMPTY, 4);
    let empty = e.mem.alloc(12) + 8;
    e.mem.set_u32(EMPTY, empty);
    e.register(0x00a5_b690, |e, a| {
        if a[0] == 0 {
            return ret(e.mem.u32(EMPTY));
        }
        let count = e.mem.u32(a[0] - 8);
        e.mem.set_u32(a[0] - 8, count + 1);
        ret(a[0])
    });
    e.register(0x00fd_f1c4, |e, a| {
        let next = e.mem.u32(a[0]) - 1;
        e.mem.set_u32(a[0], next);
        ret(next)
    });
}

fn handle(e: &mut Engine, s: &[u8]) -> u32 {
    let block = e.mem.alloc(24);
    e.mem.set_u32(block, 2);
    e.mem.set_cstr(block + 8, s);
    block + 8
}

fn empty_template(e: &mut Engine, name: u32) -> u32 {
    let t = e.mem.alloc(20);
    e.mem.set_u32(t, name);
    t
}

fn build(e: &mut Engine, c: &Case) -> Vec<u32> {
    strings(e);
    e.map(0x0109_4000, 0x1000);
    e.mem.set_cstr(0x0109_4d90, b"main");
    if c.word(0) == 0 {
        e.register(0x00aa_3e40, |_, _| ret(0));
    } else {
        e.register(0x00aa_3e40, |e, a| {
            let block = e.mem.alloc(a[1]);
            e.mem.write(block, &[0x6b; 20]);
            ret(block)
        });
    }
    let b = e.mem.alloc(20);
    e.mem.write(b, &[0x65; 20]);
    vec![b]
}

fn list_world(e: &mut Engine) {
    strings(e);
    e.map(0x011c_5000, 0x1000);
    e.register(0x00fd_f1d0, |_, _| ret(9));
    e.register(0x00fd_f1bc, |e, a| {
        let old = e.mem.u32(a[0]);
        if old == a[2] {
            e.mem.set_u32(a[0], a[1]);
        }
        ret(old)
    });
    e.register(0x00ae_8370, |e, a| {
        e.mem.set_u32(a[0], 0x8888);
        ret(0)
    });
}

fn populated(e: &mut Engine, c: &Case) -> Vec<u32> {
    list_world(e);
    let name = if c.word(0) == 0 {
        e.mem.u32(EMPTY)
    } else {
        handle(e, b"style")
    };
    let t = empty_template(e, name);
    let mut tail = 0;
    for i in 0..c.word(1) {
        let node = e.mem.alloc(12);
        if tail == 0 {
            e.mem.set_u32(t + 8, node);
        } else {
            e.mem.set_u32(tail, node);
        }
        e.mem.set_u32(node + 4, tail);
        if i != 1 {
            let value = item(e);
            e.mem.set_u32(node + 8, value);
        }
        tail = node;
    }
    e.mem.set_u32(t + 12, tail);
    e.mem.set_u32(t + 16, c.word(1));
    vec![t]
}

#[test]
fn build_templates() {
    Diff::new(entry!(0x00a0_c0c0, templates::init_template(Ptr, u32, Ptr) -> Ptr))
        .family(&DISPATCH)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            let t = build(e, c)[0];
            let name = match c.word(0) {
                0 => 0,
                1 => e.mem.u32(EMPTY),
                _ => handle(e, b"title"),
            };
            vec![t, name, 0x2345]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a0_ac80, templates::init_build(Ptr) -> Ptr))
        .family(&DISPATCH)
        .inputs(&[Input::Flag])
        .setup(build)
        .run()
        .assert_same();
    Diff::new(entry!(0x00a0_ae70, templates::add_template(Ptr, Ptr) -> Ptr))
        .family(&DISPATCH)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let b = build(e, c)[0];
            e.mem.set_u32(b + 4, 0);
            e.mem.set_u32(b + 8, 0);
            vec![b, handle(e, b"subtitle")]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a0_af10, templates::find_template(Ptr, Ptr) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Flag])
        .setup(|e, c| {
            strings(e);
            let b = e.mem.alloc(20);
            let title = handle(e, b"title");
            if c.word(1) != 0 {
                let mut node = b + 4;
                for name in [0, title, e.mem.u32(EMPTY)] {
                    let t = empty_template(e, name);
                    e.mem.set_u32(node, t);
                    let next = e.mem.alloc(8);
                    e.mem.set_u32(node + 4, next);
                    node = next;
                }
            }
            let key = match c.word(0) {
                0 => 0,
                1 => title,
                2 => handle(e, b"title"),
                3 => handle(e, b"titLe"),
                _ => handle(e, b"unknown"),
            };
            vec![b, key]
        })
        .run()
        .assert_same();
}

#[test]
fn release_templates() {
    Diff::new(entry!(0x00a0_ab70, templates::clear_template(Ptr)))
        .family(&DISPATCH)
        .family(&SHADER)
        .family(&GAME_UPDATE)
        .family(&leaf::LEAVES)
        .family(&MAGIC)
        .family(&DRAW_F)
        .inputs(&[Input::Flag, Input::Of(&[0, 1, 3])])
        .setup(populated)
        .run()
        .assert_same();
    Diff::new(entry!(0x00a0_c190, templates::destroy_template(Ptr)))
        .family(&DISPATCH)
        .family(&SHADER)
        .family(&GAME_UPDATE)
        .family(&leaf::LEAVES)
        .family(&MAGIC)
        .family(&DRAW_F)
        .inputs(&[Input::Flag, Input::Of(&[0, 1, 3])])
        .setup(populated)
        .goes_by_address(&[0x00ae_8370])
        .run()
        .assert_same();
    Diff::new(entry!(0x00a1_e1d0, templates::replace_template(Ptr, Ptr)))
        .family(&DISPATCH)
        .family(&SHADER)
        .family(&GAME_UPDATE)
        .family(&leaf::LEAVES)
        .family(&MAGIC)
        .family(&DRAW_F)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            list_world(e);
            let b = e.mem.alloc(20);
            if c.word(0) != 0 {
                let name = handle(e, b"old");
                let old = empty_template(e, name);
                e.mem.set_u32(b, old);
            }
            vec![b, 0x2345]
        })
        .goes_by_address(&[0x00ae_8370])
        .run()
        .assert_same();
    Diff::new(entry!(0x00a0_ad40, templates::destroy_build(Ptr)))
        .family(&DISPATCH)
        .family(&SHADER)
        .family(&GAME_UPDATE)
        .family(&leaf::LEAVES)
        .family(&MAGIC)
        .family(&DRAW_F)
        .inputs(&[Input::Flag, Input::Flag, Input::Flag])
        .setup(|e, c| {
            list_world(e);
            let b = e.mem.alloc(20);
            e.mem.set_u32(b + 12, 0x3456);
            e.mem.set_u8(b + 16, c.word(0) as u8);
            if c.word(1) != 0 {
                let name = handle(e, b"main");
                let t = empty_template(e, name);
                e.mem.set_u32(b, t);
            }
            if c.word(2) != 0 {
                let mut node = b + 4;
                for i in 0..3 {
                    if i != 1 {
                        let name = handle(e, b"sub");
                        let t = empty_template(e, name);
                        e.mem.set_u32(node, t);
                    }
                    if i != 2 {
                        let next = e.mem.alloc(8);
                        e.mem.set_u32(node + 4, next);
                        node = next;
                    }
                }
            }
            e.register(0x00ae_83e0, |e, a| {
                e.mem.set_u32(a[0], 0);
                e.mem.set_u32(a[0] + 4, 0);
                ret(0)
            });
            vec![b]
        })
        .goes_by_address(&[0x00ae_8370, 0x00ae_83e0])
        .run()
        .assert_same();
}

pub(super) fn text_list(e: &mut Engine, count: u32, make: impl Fn(&mut Engine, u32) -> u32) -> u32 {
    let list = e.mem.alloc(12);
    let mut previous = 0;
    for i in 0..count {
        let node = e.mem.alloc(12);
        let value = make(e, i);
        e.mem
            .set_u32(if previous == 0 { list } else { previous }, node);
        e.mem.set_u32(node + 4, previous);
        e.mem.set_u32(node + 8, value);
        previous = node;
    }
    e.mem.set_u32(list + 4, previous);
    e.mem.set_u32(list + 8, count);
    list
}

pub(super) fn text_nodes(e: &mut Engine, c: &Case) -> Vec<u32> {
    heap(e);
    vec![text_list(e, c.word(0), |_, i| 0x5210 + i)]
}

fn document(e: &mut Engine, depth: u32, count: u32) -> u32 {
    if depth == 0 {
        let glyph = e.mem.alloc(56);
        text(e, glyph + 28);
        return glyph;
    }
    text_list(e, count, |e, i| {
        if i == 1 {
            0
        } else {
            document(e, depth - 1, count)
        }
    })
}

#[test]
fn text_node_operations() {
    Diff::new(entry!(0x00a1_b940,templates::init_text_list(Ptr) -> Ptr))
        .family(&DISPATCH)
        .setup(|e, _| {
            let list = e.mem.alloc(12);
            e.mem.write(list, &[0x6b; 12]);
            vec![list]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a1_c2d0, templates::clear_text_nodes(Ptr)))
        .family(&DISPATCH)
        .inputs(&[Input::Of(&[0, 1, 3])])
        .setup(text_nodes)
        .run()
        .assert_same();
    Diff::new(entry!(0x00a1_c270, templates::prepend_text_node(Ptr, Ptr)))
        .family(&DISPATCH)
        .inputs(&[Input::Of(&[0, 1, 3])])
        .setup(|e, c| {
            let list = text_nodes(e, c)[0];
            let node = e.mem.alloc(12);
            e.mem.write(node, &[0x6b; 12]);
            vec![list, node]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a1_1c00, templates::append_text_item(Ptr, Ptr)))
        .family(&DISPATCH)
        .family(&SHADER)
        .inputs(&[Input::Of(&[0, 1, 3])])
        .setup(|e, c| {
            let list = text_nodes(e, c)[0];
            let slot = e.mem.alloc(4);
            e.mem.set_u32(slot, 0x8abc);
            vec![list, slot]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a1_c080,templates::pop_text_head(Ptr) -> u32))
        .family(&DISPATCH)
        .inputs(&[Input::Of(&[1, 3])])
        .setup(text_nodes)
        .run()
        .assert_same();
    Diff::new(entry!(0x00a1_1c40,templates::remove_text_item(Ptr, Ptr) -> u32))
        .family(&DISPATCH)
        .inputs(&[Input::Of(&[0, 1, 3]), Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            let list = text_nodes(e, c)[0];
            let slot = e.mem.alloc(4);
            e.mem.set_u32(slot, 0x5210 + c.word(1));
            vec![list, slot]
        })
        .run()
        .assert_same();
}

#[test]
fn text_teardown() {
    Diff::new(entry!(0x00a1_b970, templates::destroy_glyph(Ptr)))
        .family(&DISPATCH)
        .family(&MAGIC)
        .family(&DRAW_F)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            list_world(e);
            let glyph = e.mem.alloc(56);
            if c.word(0) != 0 {
                text(e, glyph + 28);
            }
            vec![glyph]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a1_bb10, templates::destroy_text_line(Ptr)))
        .family(&DISPATCH)
        .family(&MAGIC)
        .family(&DRAW_F)
        .family(&leaf::LEAVES)
        .family(&SHADER)
        .family(&GAME_UPDATE)
        .inputs(&[Input::Of(&[0, 1, 3])])
        .setup(|e, c| {
            list_world(e);
            vec![document(e, 1, c.word(0))]
        })
        .goes_by_address(&[0x00ae_8370])
        .run()
        .assert_same();
    Diff::new(entry!(0x00a1_ba50, templates::destroy_text_page(Ptr)))
        .family(&DISPATCH)
        .family(&MAGIC)
        .family(&DRAW_F)
        .family(&leaf::LEAVES)
        .family(&SHADER)
        .family(&GAME_UPDATE)
        .inputs(&[Input::Of(&[0, 1, 3])])
        .setup(|e, c| {
            list_world(e);
            vec![document(e, 2, c.word(0))]
        })
        .goes_by_address(&[0x00ae_8370])
        .run()
        .assert_same();
    Diff::new(entry!(0x00a1_b990, templates::destroy_text_doc(Ptr)))
        .family(&DISPATCH)
        .family(&MAGIC)
        .family(&DRAW_F)
        .family(&leaf::LEAVES)
        .family(&SHADER)
        .family(&GAME_UPDATE)
        .inputs(&[Input::Of(&[0, 1, 3])])
        .setup(|e, c| {
            list_world(e);
            vec![document(e, 3, c.word(0))]
        })
        .goes_by_address(&[0x00ae_8370])
        .run()
        .assert_same();
}
