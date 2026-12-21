//! Tile shader creation, texture binding, scissor and stencil state against the translations.

use super::{
    gamebryo_heap, loaders, obj, ret, set, setup_rsg_pools, vtable, world, Common,
    ROUNDING_BY_THREAD, VT_FN,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::{crt, dispatch, shader::tile};

pub(super) fn constructor(e: &mut Engine) {
    e.map(0x0120_2000, 0x1000);
    e.register(0x00be_2200, |_, _| Ret::default());
    e.register(0x00ec_782f, |e, a| {
        for i in 0..a[2] {
            set(e, a[0] + i * a[1], 0);
        }
        Ret::default()
    });
}

#[test]
fn construct_with_declarations() {
    Diff::new(entry!(0x00bc_aca0, tile::construct(Ptr, Ptr, Ptr) -> Ptr))
        .with_shader_doubles()
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, c| {
            constructor(e);
            loaders::stand_ins(e);
            let first = if c.word(0) == 0 {
                0
            } else {
                loaders::counted(e, 1)
            };
            let second = if c.word(1) == 0 {
                0
            } else {
                loaders::counted(e, 3)
            };
            vec![e.mem.alloc(0x90), first, second]
        })
        .run()
        .assert_same();
}

pub(super) fn declarations(e: &mut Engine, renderer: u32, shader_vt: u32, size: u32, fail: bool) {
    set(e, renderer + 0x6e8, 4);
    e.map(0, 0x1000);
    set(e, 0, shader_vt);
    for (base, slots) in [
        (0x010e_e70c, &[0x8c, 0xb4][..]),
        (shader_vt, &[0x4c, 0x13c, 0x148, 0x14c, 0x11c, 0xc0][..]),
    ] {
        e.map(base & !0xfff, 0x1000);
        for &slot in slots {
            set(e, base + slot, VT_FN + slot);
            e.register(VT_FN + slot, |_, _| Ret::default());
        }
    }

    e.register_double(0x00aa_13e0, move |e, a| {
        ret(if fail && a[0] == size {
            0
        } else {
            e.mem.alloc(a[0])
        })
    });
    e.register(0x00aa_1420, |e, a| ret(e.mem.alloc(a[0].max(4))));
    e.register(0x0040_1050, |_, _| Ret::default());
    e.register(0x00ee_88b0, |_, a| ret(a[0]));
}

#[test]
fn create_shader_and_both_declarations() {
    Diff::new(entry!(0x00bc_ae90, tile::create() -> Ptr))
        .with_shader_doubles()
        .goes_by_address(&[0x00aa_13e0, 0x00aa_1420, 0x0040_1050, 0x00ee_88b0])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            constructor(e);
            let w = world(e);
            declarations(e, w.renderer, 0x010b_b410, 0x90, c.word(0) != 0);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn inverse() {
    Diff::new(entry!(0x00bc_a050, tile::set_inverse(Ptr, u32)))
        .common()
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 0x4040_0000, 0xbf40_0000, 0x7f80_0001])])
        .setup(|e, c| {
            e.map(0x011a_d000, 0x1000);
            e.map(0x0120_2000, 0x1000);
            set(e, 0x011a_d83c, c.word(0));
            vec![e.mem.alloc(0x90), 0x123]
        })
        .run()
        .assert_same();
}

fn programs(e: &mut Engine, count: u32) -> u32 {
    let shader = e.mem.alloc(0x90);
    if count != 0 {
        for offset in (0x70..0x90).step_by(4) {
            let program = loaders::counted(e, count);
            set(e, shader + offset, program);
        }
        let pass = e.mem.alloc(0x70);
        set(e, pass + 0x64, 2);
        set(e, shader + 0x6c, pass);
    }
    shader
}

#[test]
fn compile_all_variants() {
    Diff::new(entry!(0x00bc_a0d0, tile::load_vertex(Ptr)))
        .with_compile_all_variants()
        .run()
        .assert_same();
    Diff::new(entry!(0x00bc_a240, tile::load_pixel(Ptr)))
        .with_compile_all_variants()
        .run()
        .assert_same();
}

#[test]
fn update_populated_slots() {
    Diff::new(entry!(0x00bc_a070, tile::update(Ptr)))
        .common()
        .family(&dispatch::DISPATCH)
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, c| {
            let w = super::world_named(e, false, true);
            let shader = e.mem.alloc(0x90);
            set(e, shader + 0x28, c.word(0));
            if c.word(1) != 0 {
                for offset in [0x70, 0x78, 0x80, 0x84] {
                    let program = obj(e, 0x10, e.mem.u32(w.shader));
                    set(e, shader + offset, program);
                }
            }
            vec![shader]
        })
        .run()
        .assert_same();
}

#[test]
fn release_and_delete() {
    Diff::new(entry!(0x00bc_a510, tile::destroy(Ptr)))
        .with_release_and_delete(0x00bc_a510)
        .run()
        .assert_same();
    Diff::new(entry!(0x00bc_a6c0,tile::release(Ptr) -> bool))
        .with_release_and_delete(0x00bc_a6c0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00bc_ae60,tile::delete(Ptr,u32) -> Ptr))
        .with_release_and_delete(0x00bc_ae60)
        .run()
        .assert_same();
}

pub(super) fn stages(e: &mut Engine, count: u32) -> u32 {
    let stages = e.mem.alloc(4 * count);
    for index in 0..count {
        let stage = e.mem.alloc(0x70);
        let cache = e.mem.alloc(0xb8);
        set(e, stage + 4, index);
        set(e, stage + 0x10, cache);
        set(e, stage + 0x60, 1);
        set(e, stages + 4 * index, stage);
    }
    stages
}

pub(super) fn pass_pool(e: &mut Engine, count: u32, limit: u32) {
    setup_rsg_pools(e);
    let pool = e.mem.alloc(0x18);
    let elements = stages(e, count);
    set(e, pool, elements);
    set(e, pool + 8, count);
    set(e, 0x0126_f6cc, pool);
    set(e, 0x011b_f560, limit);
    e.register(0x00e8_04d0, |e, a| {
        let pass = e.mem.alloc(0x80);
        let array = e.mem.alloc(8);
        set(e, pass + 0x24, array);
        e.mem.set_u16(pass + 0x28, 2);
        set(e, a[0], pass);
        Ret::default()
    });
    e.register(0x00be_0cf0, |e, a| {
        set(e, a[0] + 4, a[1]);
        Ret::default()
    });
    e.register(VT_FN + 0x10, |_, _| Ret::default());
}

#[test]
fn make_two_stage_pass() {
    Diff::new(entry!(0x00bc_a3c0,tile::make_pass(Ptr) -> bool))
        .with_shader_doubles()
        .goes_by_address(&[0x00e7_ecd0, 0x00ec_658f])
        .inputs(&[Input::Of(&[1, 2])])
        .setup(|e, c| {
            world(e);
            pass_pool(e, 2, c.word(0));
            vec![e.mem.alloc(0x90)]
        })
        .run()
        .assert_same();
}

#[test]
fn publish_pass_and_constant_block() {
    Diff::new(entry!(0x00bc_a500, tile::publish(Ptr, u32)))
        .common()
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            e.map(0x0126_f000, 0x1000);
            loaders::counted_objects(e);
            vec![programs(e, c.word(0)), 0x55]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bc_a6b0,tile::constant_block(Ptr) -> u32))
        .common()
        .setup(|e, _| vec![e.mem.alloc(0x90)])
        .run()
        .assert_same();
}

#[test]
fn select_programs_and_bind_textures() {
    Diff::new(entry!(0x00bc_a760, tile::bind(Ptr, Ptr)))
        .common()
        .family(&dispatch::DISPATCH)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]),
            Input::Of(&[0, 1, 2, 3]),
        ])
        .setup(|e, c| {
            let w = super::world_named(e, false, true);
            let vt = vtable(e, &[]);
            let shader = obj(e, 0x90, vt);
            for offset in (0x70..0x90).step_by(4) {
                let program = obj(e, 0x20, vt);
                set(e, program + 4, 1);
                set(e, shader + offset, program);
            }
            let property = e.mem.alloc(0xb0);
            set(e, w.geometry + 0xc, property);
            set(e, property + 0x8c, 5);
            for i in 0..3 {
                e.mem
                    .set_u8(property + 0x91 + i, ((c.word(0) >> i) & 1) as u8);
            }
            if c.word(1) & 1 != 0 {
                set(e, property + 0x60, 0xd100);
            }
            if c.word(1) & 2 != 0 {
                set(e, property + 0x64, 0xe200);
            }
            let pass = e.mem.alloc(0x70);
            let array = stages(e, 2);
            set(e, pass + 0x24, array);
            set(e, 0x0126_f74c, pass);
            set(e, 0x0126_f728, w.cache);
            e.register(0x00e7_eb00, |e, a| {
                let texture = e.mem.u32(a[0] + 8);
                set(e, a[0] + 0x64, texture);
                ret(1)
            });
            vec![shader, w.geometry]
        })
        .run()
        .assert_same();
}

#[test]
fn set_and_clear_scissor_and_stencil() {
    Diff::new(entry!(0x00bc_a980, tile::set_constants(Ptr, Ptr)))
        .with_set_and_clear_scissor_and_stencil()
        .run()
        .assert_same();
    Diff::new(entry!(0x00bc_ac60, tile::restore(Ptr, Ptr)))
        .with_set_and_clear_scissor_and_stencil()
        .run()
        .assert_same();
}

trait Fixtures {
    fn with_compile_all_variants(self) -> Diff;
    fn with_release_and_delete(self, address: u32) -> Diff;
    fn with_set_and_clear_scissor_and_stencil(self) -> Diff;
}
impl Fixtures for Diff {
    fn with_compile_all_variants(self) -> Diff {
        self.with_shader_doubles()
            .goes_by_address(&[0x00ec_61c0])
            .inputs(&[Input::Of(&[0, 1, 2])])
            .setup(|e, c| {
                loaders::stand_ins(e);
                vec![programs(e, c.word(0))]
            })
    }
    fn with_release_and_delete(self, address: u32) -> Diff {
        self.with_shader_doubles()
            .family(&crt::CRT)
            .goes_by_address(&[0x00be_0870])
            .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[2, 3])])
            .setup(move |e, c| {
                loaders::counted_objects(e);
                let shader = programs(e, c.word(0));
                gamebryo_heap(
                    e,
                    |_, _| Ret::default(),
                    |_, a| {
                        assert_eq!(a[3], 0x90);
                        Ret::default()
                    },
                );
                for addr in [0x00be_0870, 0x00be_0f10, 0x00b7_9930, 0x00b6_6f20] {
                    e.register(addr, |_, _| Ret::default());
                }
                let mut args = vec![shader];
                if address == 0x00bc_ae60 {
                    args.push(c.word(1));
                }
                args
            })
    }
    fn with_set_and_clear_scissor_and_stencil(self) -> Diff {
        self.with_shader_doubles()
            .family(&crt::CRT)
            .control_words(ROUNDING_BY_THREAD)
            .inputs(&[
                Input::Of(&[0, 1, 2, 3]),
                Input::Of(&[0, 1, 2, 3]),
                Input::Of(&[0, 1, 2]),
            ])
            .setup(|e, c| {
                let w = world(e);
                for page in [0x0120_2000, 0x0109_9000, 0x0127_0000] {
                    e.map(page, 0x1000);
                }
                set(e, crt::SSE2_AVAILABLE, 1);
                let scene = e.mem.alloc(0xc0);
                let holder = e.mem.alloc(4);
                set(e, holder, scene);
                set(e, 0x011f_91e0, if c.word(0) == 0 { 0 } else { holder });
                set(e, scene + 0xb8, w.camera);
                set(e, scene + 0xbc, 0x678);
                for (at, value) in [(0x8c, 2.5f32), (0x90, -3.25), (0x94, 7.75)] {
                    e.mem.set_f32(scene + at, value);
                }
                set(e, scene + 0x98, 1f32.to_bits());
                set(e, w.shader + 0x18, w.renderer);
                let pass = e.mem.alloc(0x70);
                set(e, 0x0126_f74c, pass);
                if c.word(0) & 1 != 0 {
                    set(e, pass + 0x44, 0xc001);
                    set(e, scene + 0x20, 0x315);
                }
                if c.word(0) & 2 != 0 {
                    set(e, pass + 0x5c, 0xc002);
                } else {
                    set(e, w.shader + 0x34, 0);
                }
                let prop = w.property;
                set(e, w.geometry + 0xc, prop);
                e.mem.set_u8(prop + 0x91, (c.word(0) & 1) as u8);
                for i in 0..9 {
                    set(e, prop + 0x68 + 4 * i, 0x3f00_0001 + i);
                }
                set(e, w.geometry + 8, if c.word(0) == 1 { 0 } else { w.data });
                set(e, w.data + 0x3c, 0x4040_0003);
                e.mem.set_u8(prop + 0xac, u8::from(c.word(1) != 0));
                for (offset, value) in [(0x9c, 7), (0xa0, 0xffff_fff9), (0xa4, 166), (0xa8, 331)] {
                    set(e, prop + offset, value);
                }
                e.mem.set_u8(0x011f_9426, u8::from(c.word(1) >= 2));
                set(e, 0x011a_d848, 0.9f32.to_bits());
                set(e, 0x011a_d84c, 0.1f32.to_bits());
                set(e, 0x0109_9378, 0x4f80_0000);
                let target = e.mem.alloc(0x10);
                set(
                    e,
                    target + 12,
                    if c.word(0) == 2 { 0x8000_0011 } else { 1080 },
                );
                let different = u32::from(c.word(1) == 2);
                e.register_double(VT_FN + 0xc8, move |_, _| ret(different));
                e.register_double(VT_FN + 0xd4, move |_, _| ret(target));
                e.register(0x00b9_84f0, |_, _| Ret::default());
                e.register(0x00b9_7d20, |_, _| Ret::default());
                let flags = e.mem.alloc(0x24);
                set(e, w.geometry + 0x10, if c.word(2) == 0 { 0 } else { flags });
                e.mem
                    .set_u16(flags + 0x18, if c.word(2) == 2 { 0x52d3 } else { 0x52d2 });
                set(e, flags + 0x1c, 0xb5);
                set(e, flags + 0x20, 0xf3);
                vec![w.shader, w.geometry]
            })
    }
}
