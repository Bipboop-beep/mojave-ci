//! The two passes differ in their blend modes, texture sources and alpha calculation.
use super::{
    gamebryo_heap, loaders, obj, ret, set, tile, vtable, world, Common, ROUNDING_BY_THREAD, VT_FN,
};
use engine_core::{
    prelude::*,
    typed::diff::{Diff, Input},
};
use engine_typed::{crt, dispatch, shader::splatter};

fn constructor(e: &mut Engine) {
    tile::constructor(e);
    set(e, 0x0101_77e8, 0.375f32.to_bits());
    set(e, 0x0101_e2bc, 0.8125f32.to_bits());
    e.register(0x00b5_5840, |e, a| {
        set(e, a[2], 0x4040);
        ret(1)
    });
}

#[test]
fn construct() {
    Diff::new(entry!(0x00b8_0d30,splatter::construct(Ptr)->Ptr))
        .with_shader_doubles()
        .setup(|e, _| {
            world(e);
            constructor(e);
            let shader = e.mem.alloc(0x84);
            e.mem.write(shader, &[0x6b; 0x84]);
            vec![shader]
        })
        .run()
        .assert_same();
}

#[test]
fn create() {
    Diff::new(entry!(0x00b8_0e70,splatter::create()->Ptr))
        .with_shader_doubles()
        .goes_by_address(&[
            0x00aa_13e0,
            0x00aa_1420,
            0x0040_1050,
            0x00ee_88b0,
            0x00ec_61c0,
            0x00e7_ecd0,
            0x00ec_658f,
            0x0040_6d00,
        ])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let w = world(e);
            constructor(e);
            loaders::stand_ins(e);
            tile::pass_pool(e, 4, 2);
            tile::declarations(e, w.renderer, 0x010a_f760, 0x84, c.word(0) != 0);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn load_and_reload() {
    Diff::new(entry!(0x00b8_0090, splatter::load_shaders(Ptr)))
        .goes_by_address(&[0x0040_6d00])
        .with_load_and_reload()
        .run()
        .assert_same();
    Diff::new(entry!(0x00b8_07d0,splatter::load_passes(Ptr)->bool))
        .goes_by_address(&[0x0040_6d00])
        .with_load_and_reload()
        .run()
        .assert_same();
    Diff::new(entry!(0x00b8_0b20,splatter::reload(Ptr)->bool))
        .goes_by_address(&[0x0040_6d00])
        .with_load_and_reload()
        .run()
        .assert_same();
}

#[test]
fn destroy() {
    Diff::new(entry!(0x00b8_0650, splatter::destroy(Ptr)))
        .with_destroy(0x00b8_0650)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b8_0e40,splatter::delete(Ptr,u32)->Ptr))
        .with_destroy(0x00b8_0e40)
        .run()
        .assert_same();
}

#[test]
fn replace_pixel_shader() {
    Diff::new(entry!(0x00b8_0600, splatter::set_pixel_shader(Ptr, Ptr)))
        .common()
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            loaders::counted_objects(e);
            let pass = e.mem.alloc(0x68);
            let old = if c.word(0) == 0 {
                0
            } else {
                loaders::counted(e, c.word(0))
            };
            set(e, pass + 0x44, old);
            vec![
                pass,
                match c.word(1) {
                    0 => 0,
                    1 => old,
                    _ => loaders::counted(e, 5),
                },
            ]
        })
        .run()
        .assert_same();
}

#[test]
fn select_and_publish() {
    Diff::new(entry!(0x00b8_0380, splatter::publish(Ptr)))
        .with_select_and_publish(0x00b8_0380)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b8_05d0, splatter::select_pass(Ptr, u32)))
        .with_select_and_publish(0x00b8_05d0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b8_07b0,splatter::splatter_record(Ptr)->u32))
        .with_select_and_publish(0x00b8_07b0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b8_07c0,splatter::declaration(Ptr,u32,u32)->u32))
        .with_select_and_publish(0x00b8_07c0)
        .run()
        .assert_same();
}

#[test]
fn bind() {
    Diff::new(entry!(0x00b8_0b30, splatter::bind(Ptr, Ptr)))
        .with_shader_doubles()
        .inputs(&[Input::Of(&[0x2f0, 0x2f1, 0x2f2]), Input::Flag])
        .setup(|e, c| {
            let w = world(e);
            set(e, 0x011f_91e4, c.word(0));
            set(e, 0x011f_edc4, 0xfefe);
            set(e, w.geometry + 0xc, w.property);
            set(e, w.property + 0x60, 0x101);
            set(e, w.property + 0x64, 0x202);
            for offset in [0x6c, 0x70] {
                let pass = e.mem.alloc(0x68);
                let array = tile::stages(e, 2);
                set(e, pass + 0x24, array);
                set(e, w.shader + offset, pass);
            }
            let image = c.word(1) * 0x505;
            e.register_double(0x00ba_3780, move |_, _| ret(image));
            e.register(VT_FN + 0xcc, |_, _| ret(2));
            e.register(VT_FN + 0x108, |_, _| ret(1));
            vec![w.shader, w.geometry]
        })
        .run()
        .assert_same();
}

#[test]
fn project_light() {
    Diff::new(entry!(0x00b8_03b0, splatter::project_light(Ptr)))
        .common()
        .family(&dispatch::DISPATCH)
        .goes_by_address(&[0x00b5_bca0, 0x00a6_fdb0, 0x0045_7990])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, c| {
            let w = super::world_named(e, false, true);
            e.map(0x0107_1000, 0x1000);
            set(e, 0x0107_18c0, 0.0001f32.to_bits());
            set(e, 0x0101_e2bc, 0.75f32.to_bits());
            e.mem.set_u64(0x0101_1590, 2.0f64.to_bits());
            for (offset, value) in [
                (0x68, 3.15f32),
                (0x74, -8.21),
                (0x80, 2.43),
                (0x8c, 1.25),
                (0x90, 0.5),
                (0x94, -2.1),
            ] {
                set(e, w.geometry + offset, value.to_bits());
            }
            let mode = c.word(0);
            e.register_double(0x00b5_bca0, move |e, a| {
                for (offset, value) in [(0, 5.71f32), (4, 1.92), (8, 0.23)] {
                    set(e, a[3] + offset, value.to_bits());
                }
                ret(if mode == 0 { 0x100 } else { 1 })
            });
            e.register_double(0x00a6_fdb0, move |e, a| {
                let (x, y) = match mode {
                    2 => (1.25f32, -0.1f32),
                    3 => (-0.2, 1.6),
                    4 => (f32::NAN, -0.0),
                    _ => (0.1123, 0.7654),
                };
                set(e, a[2], x.to_bits());
                set(e, a[3], y.to_bits());
                set(e, a[4], 0.3125f32.to_bits());
                ret(u32::from(mode != 1))
            });
            vec![w.geometry]
        })
        .run()
        .assert_same();
}

#[test]
fn set_constants() {
    Diff::new(entry!(0x00b8_0c20, splatter::set_constants(Ptr, Ptr)))
        .common()
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[
            Input::Of(&[0x2f0, 0x2f1]),
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0, 1, 2, 3]),
        ])
        .setup(|e, c| {
            let w = constants_world(e, c);
            set(e, 0x011f_91e4, c.word(0));
            set(e, w.property + 0x6c, w.property + 0x90);
            for (slot, value) in [
                (w.property + 0x90, 0.8123f32),
                (w.property + 0x28, 0.9731),
                (0x011a_d878, 0.6953),
                (0x011a_d874, 1.1713),
                (0x011f_ed90, 0.2789),
            ] {
                set(e, slot, value.to_bits());
            }
            vec![w.shader, w.geometry]
        })
        .run()
        .assert_same();
}

pub(super) fn constants_world(e: &mut Engine, c: &engine_core::typed::diff::Case) -> super::W {
    let w = world(e);
    let scene = e.mem.alloc(0xc0);
    let holder = e.mem.alloc(4);
    let pass = e.mem.alloc(0x68);
    set(e, holder, scene);
    set(e, 0x011f_91e0, holder);
    set(e, 0x0126_f74c, pass);
    set(e, scene + 0x20, c.word(2) * 0x313);
    set(e, scene + 0xb8, w.camera);
    set(e, scene + 0xbc, 0x876);
    set(e, scene + 0x98, 1.0f32.to_bits());
    set(e, w.shader + 0x18, w.renderer);
    set(e, w.geometry + 0xc, w.property);
    for (bit, map, program) in [(1, 0x30, 0x44), (2, 0x34, 0x5c)] {
        set(
            e,
            w.shader + map,
            if c.word(1) & bit == 0 { 0 } else { w.shader },
        );
        set(
            e,
            pass + program,
            if c.word(2) & bit == 0 {
                0
            } else {
                0xc000 + bit
            },
        );
    }
    e.register(VT_FN + 0x78, |_, _| ret(1));
    w
}

trait Fixtures {
    fn with_load_and_reload(self) -> Diff;
    fn with_destroy(self, address: u32) -> Diff;
    fn with_select_and_publish(self, address: u32) -> Diff;
}
impl Fixtures for Diff {
    fn with_load_and_reload(self) -> Diff {
        self.with_shader_doubles()
            .goes_by_address(&[0x00ec_61c0, 0x00e7_ecd0, 0x00ec_658f])
            .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[1, 2])])
            .setup(|e, c| {
                world(e);
                loaders::stand_ins(e);
                tile::pass_pool(e, 4, c.word(1));
                let shader = e.mem.alloc(0x84);
                if c.word(0) != 0 {
                    for offset in [0x74, 0x78, 0x7c, 0x80] {
                        let program = loaders::counted(e, c.word(0));
                        set(e, shader + offset, program);
                    }
                }
                vec![shader]
            })
    }
    fn with_destroy(self, address: u32) -> Diff {
        self.with_shader_doubles()
            .family(&crt::CRT)
            .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[2, 3])])
            .setup(move |e, c| {
                world(e);
                loaders::counted_objects(e);
                gamebryo_heap(
                    e,
                    |_, _| Ret::default(),
                    |_, a| {
                        assert_eq!(a[3], 0x84);
                        Ret::default()
                    },
                );
                for address in [0x00be_0f10, 0x00b7_9930, 0x00b6_6f20, VT_FN] {
                    e.register(address, |_, _| Ret::default());
                }
                let shader = e.mem.alloc(0x84);
                let count = c.word(0);
                if count != 0 {
                    let vt = vtable(e, &[]);
                    for offset in [0x6c, 0x70] {
                        let pass = obj(e, 0x68, vt);
                        set(e, pass + 0x64, count);
                        set(e, shader + offset, pass);
                    }
                    for slot in [
                        shader + 0x74,
                        shader + 0x78,
                        shader + 0x7c,
                        shader + 0x80,
                        0x011f_edc4,
                    ] {
                        let program = loaders::counted(e, count);
                        set(e, slot, program);
                    }
                }
                let mut args = vec![shader];
                if address == 0x00b8_0e40 {
                    args.push(c.word(1));
                }
                args
            })
    }
    fn with_select_and_publish(self, address: u32) -> Diff {
        self.common()
            .inputs(&[Input::Of(&[0x2f0, 0x2f1, 0x2f2])])
            .setup(move |e, c| {
                let w = world(e);
                e.register(VT_FN + 0x128, |_, _| Ret::default());
                set(e, w.shader + 0x28, 0xd00d);
                set(e, w.shader + 0x6c, 0xaaa1);
                set(e, w.shader + 0x70, 0xbbb2);
                match address {
                    0x00b8_05d0 => vec![w.shader, c.word(0)],
                    0x00b8_07c0 => vec![w.shader, 77, 33],
                    _ => vec![w.shader],
                }
            })
    }
}
