//! Decal program selection, constants and pass lifetime.
use super::{loaders, obj, ret, set, tile, vtable, world, Common, ROUNDING_BY_THREAD, VT_FN};
use engine_core::{
    prelude::*,
    typed::diff::{Diff, Input},
};
use engine_typed::shader::decal;

fn shader(e: &mut Engine) -> u32 {
    let w = world(e);
    e.map(0x0120_0000, 0x3000);
    set(e, 0x0120_21e0, 0x4433);
    set(e, 0x0120_21e4, 0x6677);
    set(e, 0x0120_0458, 0x7f80_0002);
    w.shader
}

#[test]
fn select() {
    Diff::new(entry!(0x00bc_b450,decal::rtti()->Ptr))
        .common()
        .run()
        .assert_same();
    Diff::new(entry!(0x00bc_b180, decal::select_pass(Ptr, u32)))
        .with_select()
        .run()
        .assert_same();
    Diff::new(entry!(0x00bc_b1d0,decal::select_matrices(Ptr,u32)->u32))
        .with_select()
        .run()
        .assert_same();
    Diff::new(entry!(0x00bc_bc90,decal::declaration(Ptr,Ptr,u32)->u32))
        .common()
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let s = shader(e);
            let geometry = e.mem.alloc(0xc0);
            set(e, geometry + 0xbc, c.word(0));
            vec![s, geometry, 7]
        })
        .run()
        .assert_same();
}

#[test]
fn bones_and_binding() {
    Diff::new(entry!(0x00bc_b460,decal::bones(Ptr,u32,u32,u32,u32,u32,u32,u32,u32)->u32))
        .common()
        .goes_by_address(&[0x00e6_fe30])
        .inputs(&[Input::Flag; 4])
        .setup(|e, c| {
            let s = shader(e);
            let first = e.mem.alloc(0x30);
            let second = e.mem.alloc(0x24);
            set(e, first + 0x28, 0x3141);
            set(e, second + 4, 0x731);
            set(e, second + 0x20, 0x8912_abcd);
            set(e, s + 0x38, c.word(2));
            set(e, s + 0x8c, c.word(3) * 0x5479);
            set(e, 0x0126_f74c, s);
            set(e, s + 0x5c, s);
            e.register(VT_FN + 0x78, |_, _| ret(1));
            e.register(0x00e6_fe30, |_, _| ret(0));
            vec![
                s,
                9,
                first * c.word(0),
                second * c.word(1),
                10,
                11,
                12,
                13,
                14,
            ]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bc_bcb0,decal::bind(Ptr,Ptr)->Ret))
        .common()
        .goes_by_address(&[0x00e7_eb00])
        .setup(|e, _| {
            let s = shader(e);
            let g = e.mem.alloc(0x10);
            let p = e.mem.alloc(0x80);
            let list = e.mem.alloc(8);
            let stage = e.mem.alloc(12);
            set(e, 0x0126_f74c, s);
            set(e, s + 0x24, list);
            set(e, list + 4, stage);
            set(e, g + 12, p);
            set(e, p + 0x7c, 0x1234);
            e.register(0x00e7_eb00, |_, _| Ret {
                eax: 4,
                edx: 0x3456,
                ..Ret::default()
            });
            vec![s, g]
        })
        .run()
        .assert_same();
}

#[test]
fn create_and_compile() {
    Diff::new(entry!(0x00bc_bf00,decal::construct(Ptr)->Ptr))
        .goes_by_address(&[0x0040_6d00])
        .with_shader_doubles()
        .setup(|e, _| {
            tile::constructor(e);
            let s = e.mem.alloc(0x90);
            e.mem.write(s, &[0x6b; 0x90]);
            vec![s]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bc_c0a0,decal::create()->Ptr))
        .with_shader_doubles()
        .goes_by_address(&[
            0x00aa_13e0,
            0x00aa_1420,
            0x0040_1050,
            0x00ee_88b0,
            0x00ec_61c0,
            0x0040_6d00,
        ])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let w = world(e);
            e.map(0x0120_2000, 0x1000);
            tile::constructor(e);
            loaders::stand_ins(e);
            tile::pass_pool(e, 4, 2);
            tile::declarations(e, w.renderer, 0x010b_b588, 0x90, c.word(0) != 0);
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bc_b4d0, decal::load_shaders(Ptr)))
        .goes_by_address(&[0x0040_6d00])
        .with_create_and_compile()
        .run()
        .assert_same();
    Diff::new(entry!(0x00bc_bc70,decal::reload(Ptr)->Ret))
        .goes_by_address(&[0x0040_6d00])
        .with_create_and_compile()
        .run()
        .assert_same();
}

#[test]
fn load_passes() {
    Diff::new(entry!(0x00bc_b7f0, decal::load_passes(Ptr)))
        .with_shader_doubles()
        .goes_by_address(&[0x00e7_ecd0, 0x00ec_658f, 0x00aa_1420, 0x0040_1050])
        .inputs(&[Input::Flag, Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            let s = shader(e);
            loaders::stand_ins(e);
            tile::pass_pool(e, 4, 2);
            let mut last = 0;
            for offset in [0x6c, 0x70] {
                if last == 0 || c.word(0) == 0 {
                    e.call(0x00e8_04d0, &args![s + offset]);
                    last = e.mem.u32(s + offset);
                    set(e, last + 0x64, 1);
                    set(e, last + 0x18, c.word(1));
                } else {
                    set(e, s + offset, last);
                }
            }
            for offset in [0x74, 0x78, 0x7c, 0x80] {
                let program = loaders::counted(e, 2);
                set(e, s + offset, program);
            }
            vec![s]
        })
        .run()
        .assert_same();
}

#[test]
fn destroy() {
    Diff::new(entry!(0x00bc_b210, decal::destroy(Ptr)))
        .with_destroy(0x00bc_b210)
        .run()
        .assert_same();
    Diff::new(entry!(0x00bc_c070,decal::delete(Ptr,u32)->Ptr))
        .with_destroy(0x00bc_c070)
        .run()
        .assert_same();
}

#[test]
fn constants() {
    Diff::new(entry!(0x00bc_bce0, decal::set_constants(Ptr, Ptr)))
        .common()
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4]),
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0, 1, 2, 3]),
        ])
        .setup(|e, c| {
            let w = super::splatter::constants_world(e, c);
            e.map(0x0120_2000, 0x1000);
            e.map(0x0101_6000, 0x1000);
            set(e, 0x0101_6248, 0.5f32.to_bits());
            set(e, w.property + 0xbc, 0.923_457f32.to_bits());
            set(e, w.property + 0x28, 0x7f80_0001);
            e.mem.set_u8(w.property + 0xc0, c.word(0) as u8);
            vec![w.shader, w.geometry]
        })
        .run()
        .assert_same();
}

trait Fixtures {
    fn with_select(self) -> Diff;
    fn with_create_and_compile(self) -> Diff;
    fn with_destroy(self, address: u32) -> Diff;
}
impl Fixtures for Diff {
    fn with_select(self) -> Diff {
        self.common()
            .goes_by_address(&[0x00a5_f860])
            .inputs(&[Input::Of(&[0x24b, 0x24c, 0x24d, 0x24e])])
            .setup(|e, c| {
                let s = shader(e);
                set(e, s + 0x6c, 0x1357);
                set(e, s + 0x70, 0x2468);
                for offset in [0x84, 0x88, 0x8c] {
                    let entry = e.mem.alloc(12);
                    set(e, entry + 8, 0x6b6b_6b6b);
                    set(e, s + offset, entry);
                }
                set(e, s + 0x34, s);
                e.register(VT_FN + 0x24, |_, _| ret(0x9876));
                e.register(0x00a5_f860, |e, a| {
                    set(e, a[0], a[1]);
                    ret(a[0])
                });
                vec![s, c.word(0)]
            })
    }
    fn with_create_and_compile(self) -> Diff {
        self.with_shader_doubles()
            .goes_by_address(&[0x00ec_61c0])
            .inputs(&[Input::Of(&[0, 1, 2])])
            .setup(|e, c| {
                let s = shader(e);
                loaders::stand_ins(e);
                e.register(VT_FN + 0x13c, |_, _| Ret {
                    eax: 0x1357,
                    edx: 0x2468,
                    ..Ret::default()
                });
                for offset in [0x74, 0x78, 0x7c, 0x80] {
                    let program = if c.word(0) == 0 {
                        0
                    } else {
                        loaders::counted(e, c.word(0))
                    };
                    set(e, s + offset, program);
                }
                vec![s]
            })
    }
    fn with_destroy(self, address: u32) -> Diff {
        self.with_shader_doubles()
            .family(&engine_typed::crt::CRT)
            .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[2, 3])])
            .setup(move |e, c| {
                world(e);
                e.map(0x0120_2000, 0x1000);
                loaders::counted_objects(e);
                super::gamebryo_heap(
                    e,
                    |_, _| Ret::default(),
                    |_, a| {
                        assert_eq!(a[3], 0x90);
                        Ret::default()
                    },
                );
                for a in [0x00be_0f10, 0x00b7_9930, 0x00b6_6f20, VT_FN] {
                    e.register(a, |_, _| ret(0));
                }
                let s = e.mem.alloc(0x90);
                let count = c.word(0);
                if count != 0 {
                    let vt = vtable(e, &[]);
                    for offset in [0x6c, 0x70] {
                        let pass = obj(e, 0x68, vt);
                        set(e, pass + 0x64, count);
                        set(e, s + offset, pass);
                    }
                    for slot in [
                        s + 0x74,
                        s + 0x78,
                        s + 0x7c,
                        s + 0x80,
                        s + 0x84,
                        s + 0x88,
                        s + 0x8c,
                        0x0120_21e0,
                        0x0120_21e4,
                    ] {
                        let program = loaders::counted(e, count);
                        set(e, slot, program);
                    }
                }
                if address == 0x00bc_c070 {
                    vec![s, c.word(1)]
                } else {
                    vec![s]
                }
            })
    }
}
