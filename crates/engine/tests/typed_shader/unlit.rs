//! Unlit property ownership, streaming, geometry and falloff through both dispatch paths.

use super::{ret, set, sky_property::stand_ins, vtable, Common, VT_FN};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::{
    draw,
    shader::{self, unlit},
};

fn property(e: &mut Engine) -> u32 {
    stand_ins(e);
    for page in [0x011f_a000, 0x011f_4000, 0x0101_2000] {
        e.map(page, 0x1000);
    }
    let o = e.mem.alloc(0x80);
    set(e, o + 0x38, 0x1234);
    set(e, 0x0101_2054, 0xbf80_0000);
    for (offset, bits) in [
        (0x70, 0x3f80_0000),
        (0x74, 0xbf80_0000),
        (0x78, 0x7f80_0001),
        (0x7c, 0x8000_0000),
    ] {
        set(e, o + offset, bits);
    }
    o
}

fn texture(e: &mut Engine, count: u32) -> u32 {
    let texture = e.mem.alloc(0x20);
    let vt = vtable(e, &[]);
    set(e, texture, vt);
    set(e, texture + 4, count);
    texture
}

#[test]
fn construction() {
    Diff::new(entry!(0x00b6_fc90, unlit::construct(Ptr) -> Ptr))
        .common()
        .goes_by_address(&[0x00a5_c200, 0x00a5_d7a0, 0x00a9_5190, 0x00a8_15c0])
        .inputs(&[Input::Flag; 2])
        .setup(|e, c| {
            let o = property(e);
            set(e, o + 0x20, c.word(0) << 31);
            set(e, o + 0x24, c.word(1));
            vec![o]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_fe80,unlit::create()->u32))
        .common()
        .goes_by_address(&[0x00a5_c200, 0x00a5_d7a0, 0x00a9_5190, 0x00a8_15c0])
        .goes_by_address(&[0x00aa_13e0])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            stand_ins(e);
            if c.word(0) == 0 {
                e.register(0x00aa_13e0, |_, _| ret(0));
            }
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_fe00,unlit::create_clone(Ptr,u32)->u32))
        .common()
        .goes_by_address(&[0x00a5_c200, 0x00a5_d7a0, 0x00a9_5190, 0x00a8_15c0])
        .goes_by_address(&[0x00aa_13e0])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let o = property(e);
            if c.word(0) == 0 {
                e.register(0x00aa_13e0, |_, _| ret(0));
            }
            let map = texture(e, 1);
            set(e, o + 0x60, map);
            vec![o, 0x58]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_f540, unlit::copy_members(Ptr, Ptr, u32)))
        .common()
        .goes_by_address(&[0x00a5_c200, 0x00a5_d7a0, 0x00a9_5190, 0x00a8_15c0])
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[1, 2])])
        .setup(|e, c| {
            let o = property(e);
            let clone = e.mem.alloc(0x80);
            let map = texture(e, c.word(1));
            let other = texture(e, 3);
            set(e, o + 0x60, if c.word(0) == 0 { 0 } else { map });
            set(
                e,
                clone + 0x60,
                match c.word(0) {
                    1 => 0,
                    2 => map,
                    _ => other,
                },
            );
            set(e, other + 4, c.word(1));
            vec![o, clone, 0x66]
        })
        .run()
        .assert_same();
}

#[test]
fn destruction() {
    Diff::new(entry!(0x00b6_fd30, unlit::destroy(Ptr)))
        .common()
        .goes_by_address(&[0x00a5_c200, 0x00a5_d7a0, 0x00a9_5190, 0x00a8_15c0])
        .goes_by_address(&[0x00a5_c240])
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag])
        .setup(|e, c| {
            let o = property(e);
            if c.word(0) != 0 {
                let map = texture(e, c.word(0));
                set(e, o + 0x60, map);
            }
            set(e, o + 0x64, c.word(1) * 0x1000);
            vec![o]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_fef0,unlit::delete(Ptr,u32)->Ptr))
        .common()
        .goes_by_address(&[0x00a5_c200, 0x00a5_d7a0, 0x00a9_5190, 0x00a8_15c0])
        .goes_by_address(&[0x00a5_c240, 0x00aa_1460])
        .inputs(&[Input::Of(&[2, 3])])
        .setup(|e, c| vec![property(e), c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn texture_access() {
    Diff::new(entry!(0x00b6_fd00,unlit::rtti(Ptr)->u32))
        .with_shader_doubles()
        .goes_by_address(&[0x00a5_c200, 0x00a5_d7a0, 0x00a9_5190, 0x00a8_15c0])
        .setup(|e, _| vec![property(e)])
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_fd10, unlit::set_clamp(Ptr, u32)))
        .with_shader_doubles()
        .goes_by_address(&[0x00a5_c200, 0x00a5_d7a0, 0x00a9_5190, 0x00a8_15c0])
        .setup(|e, _| vec![property(e), 0x102])
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_fd20,unlit::base_map(Ptr)->u32))
        .with_shader_doubles()
        .goes_by_address(&[0x00a5_c200, 0x00a5_d7a0, 0x00a9_5190, 0x00a8_15c0])
        .setup(|e, _| {
            let o = property(e);
            set(e, o + 0x60, 0x3456);
            vec![o]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_f520, unlit::preload(Ptr)))
        .with_shader_doubles()
        .goes_by_address(&[0x00a5_c200, 0x00a5_d7a0, 0x00a9_5190, 0x00a8_15c0])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let o = property(e);
            let renderer = texture(e, 1);
            set(e, 0x011f_4748, renderer);
            set(e, o + 0x60, c.word(0) * 0x456);
            e.register(VT_FN + 0xe0, |_, _| Ret::default());
            vec![o]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_f4f0, unlit::post_link(Ptr, u32)))
        .with_shader_doubles()
        .goes_by_address(&[0x00a5_c200, 0x00a5_d7a0, 0x00a9_5190, 0x00a8_15c0])
        .goes_by_address(&[0x00a5_c6a0])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let o = property(e);
            set(e, o + 0x64, c.word(0) * 0x987);
            e.register(0x00a5_c6a0, |_, _| Ret::default());
            e.register(0x00b5_5840, |e, a| {
                set(e, a[2], 0x3456);
                Ret::default()
            });
            vec![o, 0x505]
        })
        .run()
        .assert_same();
}

#[test]
fn streaming() {
    Diff::new(entry!(0x00b6_fb20, unlit::load_binary(Ptr, u32)))
        .common()
        .goes_by_address(&[0x00a5_c200, 0x00a5_d7a0, 0x00a9_5190, 0x00a8_15c0])
        .goes_by_address(&[0x0040_37f0, 0x00aa_10f0])
        .inputs(&[Input::Of(&[0x1e, 0x1f])])
        .setup(|e, c| {
            let o = property(e);
            let stream = e.mem.alloc(0x254);
            let reader = e.mem.alloc(0x10);
            set(e, stream + 4, c.word(0));
            set(e, stream + 0x24c, reader);
            set(e, reader + 8, VT_FN + 8);
            e.register(VT_FN + 8, |e, a| {
                let pos = e.mem.u32(a[0] + 4);
                set(e, a[1], pos + 101);
                ret(4)
            });
            e.register(0x00a6_4ce0, |e, a| {
                set(e, a[1], 0x987);
                Ret::default()
            });
            e.register(0x0040_37f0, |e, a| {
                set(e, a[0], a[1]);
                ret(1)
            });
            vec![o, stream]
        })
        .goes_by_address(&[0x00a6_4ce0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_fc20, unlit::save_binary(Ptr, u32)))
        .common()
        .goes_by_address(&[0x00a5_c200, 0x00a5_d7a0, 0x00a9_5190, 0x00a8_15c0])
        .setup(|e, _| {
            let o = property(e);
            let stream = e.mem.alloc(0x254);
            let writer = e.mem.alloc(0x10);
            set(e, stream + 0x250, writer);
            set(e, writer + 12, VT_FN + 12);
            set(e, o + 0x64, 0x678);
            e.register(VT_FN + 12, |e, a| ret(e.mem.u32(a[3])));
            vec![o, stream]
        })
        .goes_by_address(&[0x00a6_4160])
        .run()
        .assert_same();
}

#[test]
fn falloff() {
    Diff::new(entry!(0x00b6_f4a0, unlit::falloff(Ptr, u32)))
        .common()
        .goes_by_address(&[0x00a5_c200, 0x00a5_d7a0, 0x00a9_5190, 0x00a8_15c0])
        .setup(|e, _| {
            let o = property(e);
            let values = e.mem.alloc(16);
            set(e, values, 0x7f80_1234);
            set(e, values + 8, 0x8000_0000);
            vec![o, values]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_fa40, unlit::falloff_tree(u32, u32)))
        .common()
        .goes_by_address(&[0x00a5_c200, 0x00a5_d7a0, 0x00a9_5190, 0x00a8_15c0])
        .goes_by_address(&[0x00a5_9d30])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5]), Input::Flag, Input::Flag])
        .setup(|e, c| {
            let o = property(e);
            let values = e.mem.alloc(16);
            let root = e.mem.alloc(0xb0);
            let child = texture(e, 1);
            let vt = vtable(e, &[]);
            set(e, root, vt);
            let mode = c.word(0);
            let list = e.mem.alloc(0x14);
            set(e, o + 0x1c, if mode == 3 { 0x14 } else { 0x15 });
            set(e, o + 0x20, 64 * c.word(1));
            if mode == 5 {
                set(e, o + 0x3c, list);
                set(e, list + 0x10, 5);
            }
            set(
                e,
                values,
                if c.word(2) == 0 {
                    0xbf80_0000
                } else {
                    0x3f80_0000
                },
            );
            let children = e.mem.alloc(8);
            set(e, children + 4, child);
            set(e, root + 0xa0, children);
            e.mem.set_u16(root + 0xa6, 2);
            e.register_double(VT_FN + 0x1c, move |_, a| ret(u32::from(a[0] == child)));
            e.register_double(VT_FN + 12, move |_, _| {
                ret(if mode == 1 { 0 } else { root })
            });
            e.register_double(0x00a5_9d30, move |_, _| ret(if mode == 2 { 0 } else { o }));
            vec![if mode == 0 { 0 } else { root }, values]
        })
        .run()
        .assert_same();
}

#[test]
fn geometry() {
    Diff::new(entry!(0x00b7_00d0,unlit::setup_geometry(Ptr,u32)->bool))
        .common()
        .goes_by_address(&[0x00a5_c200, 0x00a5_d7a0, 0x00a9_5190, 0x00a8_15c0])
        .goes_by_address(&[
            0x00a5_9d30,
            0x00a5_b230,
            0x00aa_13e0,
            0x0043_91c0,
            0x0049_ed90,
            0x0043_93c0,
            0x0043_9390,
            0x0043_93e0,
            0x0043_9410,
            0x00a5_a040,
        ])
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]),
            Input::Flag,
            Input::Flag,
        ])
        .setup(|e, c| {
            let o = property(e);
            let geom = e.mem.alloc(0xc0);
            let vt = vtable(e, &[]);
            set(e, geom, vt);
            let data = e.mem.alloc(0x30);
            set(e, geom + 0xb8, data);
            set(e, data + 0x28, c.word(1));
            set(e, geom + 0xbc, c.word(2));
            let mode = c.word(0);
            let old = e.mem.alloc(0x1c);
            if mode != 2 {
                set(e, geom + 0x9c, old);
            }
            if mode == 6 {
                set(e, o + 0x24, 0x80020);
                set(e, o + 0x20, 2);
            }
            e.mem.set_u16(
                old + 0x18,
                match mode {
                    3 => 0x1e,
                    4 => 0x2c,
                    _ => 0x160d,
                },
            );
            e.mem.set_u8(old + 0x1a, 197);
            e.register_double(VT_FN + 0x30, move |_, _| ret(u32::from(mode != 0)));
            e.register_double(VT_FN + 8, move |_, _| {
                ret(if mode == 1 { 0x0120_2560 } else { 0 })
            });
            e.register_double(0x00a5_9d30, move |_, _| {
                ret(if mode == 5 { 0 } else { old })
            });
            if mode == 7 {
                e.register(0x00aa_13e0, |_, _| ret(0));
            }
            e.register(0x0043_91c0, |_, a| ret(a[0]));
            for addr in [
                0x00a5_b230,
                0x0049_ed90,
                0x0043_93c0,
                0x0043_9390,
                0x0043_93e0,
                0x0043_9410,
                0x00a5_a040,
            ] {
                e.register(addr, |_, _| Ret::default());
            }
            vec![o, geom]
        })
        .run()
        .assert_same();
}

#[test]
fn shader_initialization() {
    Diff::new(entry!(0x00bc_2940, shader::initialize()))
        .common()
        .goes_by_address(&[0x00a5_c200, 0x00a5_d7a0, 0x00a9_5190, 0x00a8_15c0])
        .inputs(&[Input::Of(&[0, 2])])
        .setup(|e, c| {
            e.map(0x0120_1000, 0x1000);
            set(e, 0x0120_1f70, 0xff00 | c.word(0));
            e.register(0x00b4_e270, |_, _| Ret::default());
            e.map(0x011f_a000, 0x1000);
            e.register(0x00aa_3e40, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(0x00a5_b690, |_, a| a[0].into_ret());
            vec![]
        })
        .goes_by_address(&[0x00b4_e270])
        .run()
        .assert_same();
    Diff::new(entry!(0x00b7_04c0, shader::lighting::reset_lights(i32)))
        .common()
        .goes_by_address(&[0x00a5_c200, 0x00a5_d7a0, 0x00a9_5190, 0x00a8_15c0])
        .inputs(&[Input::Of(&[u32::MAX, 0, 4, 7, 8]), Input::Flag])
        .setup(|e, c| {
            for page in [0x011f_a000, 0x011a_9000, 0x0101_7000] {
                e.map(page, 0x1000);
            }
            e.mem.write(0x011f_a060, &[0x6b; 0x240]);
            set(e, 0x011f_a578, 0x1200 | c.word(1));
            set(e, 0x0101_7d00, 0x7f80_4321);
            for offset in [0, 4, 8, 12] {
                set(e, 0x011a_9bd0 + offset, offset + 1);
                set(e, 0x011f_a568 + offset, offset + 11);
            }
            vec![c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn viewer_strings() {
    Diff::new(entry!(0x00b6_ff20, unlit::viewer_strings(Ptr, u32)))
        .with_viewer_strings(0x00b6_ff20)
        .goes_by_address(&[0x0096_ad30])
        .run()
        .assert_same();
    Diff::new(entry!(0x00b8_1520, unlit::splatter_strings(Ptr, u32)))
        .with_viewer_strings(0x00b8_1520)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b7_1450, unlit::lighting_strings(Ptr, u32)))
        .with_viewer_strings(0x00b7_1450)
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_44a0, unlit::decal_strings(Ptr, u32)))
        .with_viewer_strings(0x00bb_44a0)
        .run()
        .assert_same();
}

pub(super) trait Fixtures {
    fn with_viewer_strings(self, address: u32) -> Diff;
}
impl Fixtures for Diff {
    fn with_viewer_strings(self, address: u32) -> Diff {
        self.with_shader_doubles()
            .goes_by_address(super::base_property::VIEWER)
            .goes_by_address(&[0x00c4_bb40])
            .goes_by_address(&[0x00a5_c200, 0x00a5_d7a0, 0x00a9_5190, 0x00a8_15c0])
            .family(&draw::DRAW)
            .goes_by_address(&[
                0x00a7_d330,
                0x00a7_d490,
                0x00a7_d510,
                0x00a7_d5a0,
                0x0096_ae90,
                0x00a7_d550,
                0x00a7_d5e0,
            ])
            .inputs(&[Input::Flag; 2])
            .setup(move |e, c| {
                let o = property(e);
                super::base_property::labels(e);
                let array = e.mem.alloc(0x10);
                let elements = e.mem.alloc(128);
                set(e, 0x011f_a05c, 0x500);
                e.map(0x011f_f000, 0x1000);
                set(e, 0x011f_f0f4, 0x600);
                set(e, 0x011f_a560, 0x700);
                set(e, 0x0120_05b8, 0x800);
                set(e, array + 4, elements);
                e.mem.set_u16(array + 14, 3);
                set(e, o + 0x20, c.word(0) * 64);
                if matches!(address, 0x00b7_1450 | 0x00bb_44a0) {
                    let light = e.mem.alloc(0x120);
                    let data = e.mem.alloc(0x40);
                    set(e, light + 0xf8, data);
                    super::light_list(e, o, 2 * c.word(0), light, 0);
                    if c.word(1) != 0 {
                        e.mem.set_u16(light + 0x110, 4);
                    }
                    set(e, o + 0x68, 0x10002);
                } else {
                    set(e, o + 0x60, 0x770);
                    set(e, o + 0x64, 0x880);
                }
                let name = c.word(1) * 0x777;
                e.register_double(0x00c4_bb40, move |_, _| ret(name));
                for addr in [
                    0x00a7_d330,
                    0x00a7_d490,
                    0x00a7_d510,
                    0x00a7_d5a0,
                    0x00a7_d550,
                    0x00a7_d5e0,
                ] {
                    e.register(addr, |_, a| ret(a[0]));
                }
                e.register(0x0096_ad30, |e, a| {
                    e.mem.set_u16(a[0] + 8, u16::try_from(a[1]).unwrap());
                    Ret::default()
                });
                e.register(0x0096_ae90, |e, a| {
                    let slot = e.mem.u32(a[0] + 4) + 4 * a[1];
                    let value = e.mem.u32(a[2]);
                    set(e, slot, value);
                    e.mem.set_u16(a[0] + 10, u16::try_from(a[1] + 1).unwrap());
                    Ret::default()
                });
                vec![o, array]
            })
    }
}
