use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::nimain::{bs_stream, NIMAIN};

use engine_typed::havok::blend_controller::NiTLargeArray;
fn stream(diff: Diff) -> Diff {
    diff.family_with_doubles(&NIMAIN).goes_by_address(&[
        0x00ec_6e30,
        0x0040_5430,
        0x0065_32c0,
        0x0066_b0d0,
        0x0068_ac40,
        0x0085_3130,
        0x00a4_7600,
        0x00a5_3c30,
        0x00a6_1b90,
        0x00a6_1c50,
        0x00aa_10f0,
        0x00aa_1380,
        0x00aa_13e0,
        0x00aa_1460,
        0x00aa_1a20,
        0x00aa_1a30,
        0x00b5_7ea0,
        0x00c1_d790,
        0x00c6_4c40,
        0x00ec_2f00,
        0x00ec_6130,
        0x00ec_65a6,
        0x00ec_6bd2,
        0x00ec_7ec0,
    ])
}
fn block(e: &mut Engine, size: u32, data: &[u32]) -> u32 {
    let p = e.mem.alloc(size);
    for (index, &v) in data.iter().enumerate() {
        e.mem.set_u32(p + u32::try_from(index).unwrap() * 4, v);
    }
    p
}
fn answer(e: &mut Engine, at: u32, value: u32) {
    e.register_double(at, move |_, _| value.into_ret());
}
fn text(e: &mut Engine, bytes: &[u8]) -> u32 {
    let p = e.mem.alloc(80);
    e.mem.write(p, bytes);
    p
}
fn counted(e: &mut Engine) -> u32 {
    let v = block(e, 8, &[0, 0x0300_0010]);
    block(e, 0x20, &[v, 1, 0x1234])
}
fn references(e: &mut Engine) {
    for (at, delta) in [(0x00fd_f1c0, 1), (0x00fd_f1c4, u32::MAX)] {
        e.register_double(at, move |e, a| {
            let n = e.mem.u32(a[0]).wrapping_add(delta);
            e.mem.set_u32(a[0], n);
            n.into_ret()
        });
    }
    e.register(0x0300_0010, |e, a| {
        e.mem.set_u32(a[0] + 8, 0xd00d);
        Ret::default()
    });
    e.register(0x00c1_d790, |e, a| e.mem.alloc(4 * a[0]).into_ret());
    e.register(0x00a4_7600, |e, a| {
        if a[0] != 0 {
            let n = e.mem.u32(a[0] - 4);
            for i in 0..n {
                let p = e.mem.u32(a[0] + 4 * i);
                if p != 0 {
                    e.call(0x00fd_f1c4, &[p + 4]);
                }
            }
        }
        Ret::default()
    });
}
fn array(e: &mut Engine) -> u32 {
    references(e);
    let p = counted(e);
    let q = counted(e);
    let slots = block(e, 20, &[4, p, 0, q, 0]) + 4;
    block(e, 24, &[0, slots, 4, 3, 2, 3])
}
#[test]
fn large_array() {
    Diff::new(entry!(
        0x00a6_4fe0,
        bs_stream::resize(Ptr<NiTLargeArray>, u32)
    ))
    .with(stream)
    .inputs(&[Input::Of(&[0, 1, 2, 4, 6])])
    .setup(|e, c| vec![array(e), c.word(0)])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00cc_1a10,
        bs_stream::set_at(Ptr<NiTLargeArray>, u32, Ptr)
    ))
    .with(stream)
    .inputs(&[Input::Of(&[0, 1, 3]), Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let a = array(e);
        let first = e.mem.u32(e.mem.u32(a + 4));
        let value = match c.word(1) {
            0 => 0,
            1 => first,
            _ => counted(e),
        };
        vec![a, c.word(0), block(e, 4, &[value])]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00c3_b970, bs_stream::assign(Ptr, u32) -> Ptr))
        .with(stream)
        .inputs(&[Input::Flag, Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            references(e);
            let p = counted(e);
            let q = match c.word(1) {
                0 => 0,
                1 => p,
                _ => counted(e),
            };
            vec![block(e, 4, &[p * c.word(0)]), q]
        })
        .run()
        .assert_same();
}
#[test]
fn reference_lifetime() {
    Diff::new(entry!(0x00c3_b9f0, bs_stream::delete_reference(Ptr, u32) -> Ptr))
        .with(stream)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            for at in [0x00c6_4780, 0x00a5_d3d0, 0x00aa_1460] {
                answer(e, at, 0);
            }
            vec![block(e, 12, &[0, 2, 0x1234]), c.word(0)]
        })
        .goes_by_address(&[0x00c6_4780])
        .run()
        .assert_same();

    Diff::new(entry!(0x00c3_bab0, bs_stream::destroy_nodes(Ptr)))
        .with(stream)
        .inputs(&[Input::Of(&[0, 2])])
        .setup(|e, c| {
            for at in [0x00aa_10f0, 0x00a5_d3d0] {
                answer(e, at, 0);
            }
            let n = c.word(0);
            let base = block(e, 12, &[7, 8, 9]);
            vec![block(e, 24, &[0, 0, 0, base, 3 + (n << 16), n])]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c3_b370, bs_stream::free_objects(Ptr)))
        .with(stream)
        .setup(|e, _| {
            answer(e, 0x00a6_44f0, 0);
            answer(e, 0x00a6_4ca0, 0);
            let s = e.mem.alloc(0x600);
            for off in [0x25c, 0x26c, 0x260, 0x270] {
                e.mem.set_u32(s + off, 99);
            }
            vec![s]
        })
        .run()
        .assert_same();
}
fn file(e: &mut Engine, mode: u32) -> (u32, u32, u32) {
    let vt = block(e, 4, &[0x0300_0020]);
    let file = block(e, 16, &[vt]);
    let path = text(e, b"data/test.nif\0");
    answer(e, 0x0300_0020, 0);
    answer(e, 0x00aa_1a20, if mode == 0 { 0 } else { file });
    answer(e, 0x00a6_3330, 0x102);
    answer(e, 0x00a6_3380, 0x1ff);
    answer(e, 0x00aa_1380, 0);
    (e.mem.alloc(0x600), path, if mode == 2 { file } else { 0 })
}
#[test]
fn scene_files() {
    Diff::new(entry!(0x00c3_a8a0, bs_stream::load(Ptr, u32, u32) -> u8))
        .with(stream)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            let (s, p, f) = file(e, c.word(0));
            vec![s, p, f]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c3_a950, bs_stream::save(Ptr, u32) -> u8))
        .with(stream)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let (s, p, _) = file(e, c.word(0));
            vec![s, p]
        })
        .run()
        .assert_same();
}
const RTTI: u32 = 0x0300_0030;
const NODE: u32 = 0x0300_0040;
fn object(e: &mut Engine, name: u32, rtti: u32) -> u32 {
    let vt = block(e, 0x70, &[0, 0, RTTI, NODE]);
    for off in [0x34, 0x48, 0x4c, 0x50, 0x6c] {
        e.mem.set_u32(vt + off, 0x0310_0000 + off);
    }
    e.register(RTTI, |e, a| e.mem.u32(a[0] + 12).into_ret());
    e.register(NODE, |e, a| e.mem.u32(a[0] + 16).into_ret());
    block(e, 0xa8, &[vt, 1, name, rtti])
}
#[test]
fn load_link_postlink() {
    Diff::new(entry!(0x00c3_ac10, bs_stream::load_stream(Ptr) -> u8))
        .with(stream)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]), Input::Of(&[1, 2, 4])])
        .setup(|e, c| {
            let mode = c.word(0);
            let s = e.mem.alloc(0x600);
            let root = object(e, 0, 0);
            e.mem.set_u32(s, e.mem.u32(root));
            let parent = block(e, 8, &[0, 0x011f_4304]);
            let a = object(e, 19, parent);
            let b = object(e, 28, 0);
            let v = block(e, 8, &[a, b]);
            e.mem.set_u32(s + 0x5c4, if mode == 0 { 0 } else { 12 });
            e.mem.set_u32(s + 0x1f0, v);
            e.mem.set_u32(s + 0x1f4, 2);
            e.mem.set_u32(s + 0xd8, c.word(1));
            e.mem.set_u32(s + 0x28c, if mode == 3 { 2 } else { 0 });
            for off in [0x294, 0x298, 0x29c] {
                e.mem.set_u32(s + off, 7);
            }
            for at in [
                0x00a6_5c60,
                0x00a6_44f0,
                0x00a6_47f0,
                0x00a6_3d10,
                0x00a6_4ca0,
            ] {
                answer(e, at, 0x123);
            }
            e.register(0x00a6_3630, |_, a| {
                if a[0] == 0x010c_1358 {
                    2u32.into_ret()
                } else {
                    4u32.into_ret()
                }
            });
            answer(e, 0x0310_0034, u32::from(mode != 1));
            answer(e, 0x00a6_5800, u32::from(mode != 2));
            answer(e, 0x0310_004c, 1);
            answer(e, 0x0310_0050, u32::from(mode != 4));
            answer(e, 0x0310_006c, 1);
            e.register_double(0x0310_0048, move |e, _| {
                if mode == 5 {
                    e.mem.set_u32(s + 0x28c, 2);
                }
                Ret::default()
            });
            e.register_double(0x0085_3130, move |e, a| {
                e.mem.set_u32(a[2], if mode == 6 { a[1] } else { 0 });
                u32::from(mode == 6).into_ret()
            });
            vec![s]
        })
        .run()
        .assert_same();
}
#[test]
fn reference_walk() {
    Diff::new(entry!(
        0x00c3_a9c0,
        bs_stream::visit_reference(Ptr, u32, u32)
    ))
    .with(stream)
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 4, 0x80, 0x95])])
    .setup(|e, c| {
        let mode = c.word(0);
        let s = e.mem.alloc(0x600);
        if mode != 0 {
            e.mem.set_u32(s + 0x5c4, 0x1234);
        }
        let root = object(e, 41, 0);
        let child = object(e, 42, 0);
        e.mem.set_u32(child + 16, child);
        let texture = object(e, 43, 0);
        let property = object(e, 0, 0x011f_49a4);
        let map = block(e, 12, &[0, 0, texture]);
        let maps = block(e, 4, &[map]);
        e.mem.set_u32(property + 32, maps);
        let tail = block(e, 12, &[0, 0, property]);
        let link = block(e, 12, &[tail, 0, 0]);
        e.mem.set_u32(root + 0x24, link);
        let children = block(e, 12, &[child, 0, texture]);
        e.mem.set_u32(root + 16, root);
        e.mem.set_u32(root + 0xa0, children);
        e.mem.set_u16(root + 0xa6, 3);
        e.register_double(0x0065_32c0, move |_, a| {
            u32::from(a[0] == root || a[0] == child).into_ret()
        });
        answer(e, 0x0085_3130, u32::from(mode == 2));
        answer(e, 0x00ec_2f00, 0);
        answer(e, 0x0040_5430, 1);
        vec![s, root, c.word(1)]
    })
    .run()
    .assert_same();
}

fn save_scene(e: &mut Engine, mode: u32) -> u32 {
    references(e);
    let s = e.mem.alloc(0x600);
    if mode != 0 {
        e.mem.set_u32(s + 0x5c4, 0x456);
    }
    let ref_list = e.mem.alloc(24);
    e.mem.set_u32(s + 0x5c8, ref_list);
    e.mem.set_u32(ref_list + 4, 2);
    e.mem.set_u32(s + 0x200, 4);
    answer(e, 0x00a6_63e0, 0x1ab);
    answer(e, 0x00a5_3c30, u32::from(mode == 1));
    answer(e, 0x0065_32c0, u32::from(mode >= 3));
    e.register_double(0x0085_3130, move |e, a| {
        let found = u32::from(mode >= 4);
        e.mem.set_u32(a[2], found);
        found.into_ret()
    });
    e.register_double(0x00aa_13e0, move |e, a| {
        if mode == 5 {
            0u32.into_ret()
        } else {
            e.mem.alloc(a[0]).into_ret()
        }
    });
    e.register(0x00a5_d3a0, |e, a| {
        e.mem.set_u32(a[0] + 4, 1);
        a[0].into_ret()
    });
    e.register(0x00c6_4780, |e, a| {
        e.mem.set_u32(a[0] + 8, a[1]);
        Ret::default()
    });
    for at in [
        0x00c6_4c40,
        0x00b5_7ea0,
        0x0068_ac40,
        0x00a6_6370,
        0x00a6_6850,
    ] {
        answer(e, at, 0x1fe);
    }
    s
}
#[test]
fn save_references() {
    Diff::new(entry!(0x00c3_afc0, bs_stream::register_object(Ptr, u32) -> u8))
        .with(stream)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5]), Input::Flag])
        .setup(|e, c| vec![save_scene(e, c.word(0)), counted(e) * c.word(1)])
        .goes_by_address(&[0x00c6_4780])
        .run()
        .assert_same();

    Diff::new(entry!(0x00c3_b270, bs_stream::save_stream(Ptr) -> u8))
        .with(stream)
        .inputs(&[Input::Of(&[0, 1, 5])])
        .setup(|e, c| vec![save_scene(e, c.word(0))])
        .run()
        .assert_same();
}
fn string_at(e: &mut Engine, p: u32, s: &[u8]) {
    e.map(p, 32);
    e.mem.write(p, s);
}
fn loaders(e: &mut Engine, mode: u32) {
    e.map(0x011f_4784, 4);
    e.mem.set_u32(0x011f_4784, 0x12345);
    e.register_double(0x00a5_3c30, move |e, a| {
        if mode == 3 {
            e.mem.set_u32(a[2], 0x881);
        }
        u32::from(mode == 3).into_ret()
    });
    e.register(0x00aa_3e40, |e, a| e.mem.alloc(a[1]).into_ret());
    e.register_double(0x00fd_f164, move |e, a| {
        if mode == 0 {
            return 0u32.into_ret();
        }
        if a[1] == 0 {
            e.mem.write(a[3], b"Head\0Eyes\0\0");
            10u32.into_ret()
        } else if mode == 1 {
            0u32.into_ret()
        } else {
            e.mem.write(a[3], b"Class\0");
            5u32.into_ret()
        }
    });
    answer(e, 0x00a6_4900, 1);
}
#[test]
fn loader_names() {
    Diff::new(entry!(0x00c3_a6d0, bs_stream::init_loaders()))
        .with(stream)
        .setup(|e, _| {
            loaders(e, 0);
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c3_b3c0, bs_stream::find_loader(u32) -> u32))
        .with(stream)
        .inputs(&[Input::Of(&[2, 3])])
        .setup(|e, c| {
            loaders(e, c.word(0));
            vec![text(e, b"Key\0")]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c3_b3f0, bs_stream::read_loaders(u32)))
        .with(stream)
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            loaders(e, c.word(0));
            string_at(e, 0x0101_3444, b"\\\0");
            string_at(e, 0x010c_1488, b"Loaders.ini\0");
            let s: &[u8] = match c.word(1) {
                0 => b"a\0",
                1 => b"Data\\\0",
                _ => b"custom.ini\0",
            };
            vec![text(e, s)]
        })
        .run()
        .assert_same();
}
fn texture(e: &mut Engine, mode: u32) -> u32 {
    string_at(e, 0x0107_24e8, b"..\\\0");
    string_at(e, 0x010a_9470, b"data\0");
    e.register(0x00ec_6e30, |e, a| {
        let p = e.mem.cstr(a[0]).iter().rposition(|&x| u32::from(x) == a[1]);
        p.map_or(0, |i| a[0] + u32::try_from(i).unwrap()).into_ret()
    });
    e.register(0x00ec_7ec0, |e, a| {
        u32::from(!e.mem.cstr(a[0]).starts_with(b"data")).into_ret()
    });
    let path: &[u8] = match mode {
        0 => b"noext\0",
        1 => b"dir_a\\t.dds\0",
        2 => b"t_n.dds\0",
        3 => b"D:\\t.dds\0",
        4 => b"\\t.dds\0",
        _ => b"data\\t.dds\0",
    };
    text(e, path)
}
#[test]
fn texture_siblings() {
    Diff::new(entry!(0x00c3_b7e0, bs_stream::texture_path(u32, u32, u32)))
        .with(stream)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, c| vec![e.mem.alloc(260), texture(e, c.word(0)), text(e, b"_g\0")])
        .run()
        .assert_same();

    Diff::new(entry!(0x00c3_b5e0, bs_stream::load_textures(Ptr, u32)))
        .with(stream)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            references(e);
            let mode = c.word(0);
            let path = texture(e, 2);
            e.map(0x011a_f484, 12);
            e.map(0x0109_b220, 4);
            e.mem.set_u32(0x0109_b220, 0);
            let a = text(e, b"_a\0");
            let b = text(e, b"_b\0");
            e.mem.set_u32(0x011a_f484, a);
            e.mem.set_u32(0x011a_f488, b);
            e.mem.set_u32(0x011a_f48c, 0);
            e.register_double(0x00a6_1b90, move |e, a| {
                if mode == 1 {
                    let p = counted(e);
                    e.mem.set_u32(a[1], p);
                }
                u32::from(mode == 1).into_ret()
            });
            answer(e, 0x00aa_1a30, u32::from(mode > 1));
            e.register(0x00a5_b690, |e, _| (block(e, 16, &[1]) + 8).into_ret());
            e.register_double(0x00a5_fd70, move |e, _| {
                if mode == 2 {
                    0u32.into_ret()
                } else {
                    counted(e).into_ret()
                }
            });
            e.register(0x0066_b0d0, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                if a[1] != 0 {
                    e.call(0x00fd_f1c0, &[a[1] + 4]);
                }
                a[0].into_ret()
            });
            answer(e, 0x00a6_1c50, 0);
            vec![e.mem.alloc(0x600), path]
        })
        .run()
        .assert_same();
}
