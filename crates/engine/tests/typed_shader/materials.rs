//! PAR2, skin and hair shaders with sparse programs and live declarations.
use super::{gamebryo_heap, loaders, obj, ret, set, tile, vtable, world, Common, VT_FN};
use engine_core::{
    prelude::*,
    typed::diff::{Diff, Input},
};
use engine_typed::{cell_refs, crt, shader::materials};

fn programs(e: &mut Engine, size: u32, count: u32) -> u32 {
    e.map(0x011f_9000, 0x1000);
    e.map(0x011f_d000, 0x1000);
    e.map(0x0120_2000, 0x1000);
    loaders::stand_ins(e);
    let vt = vtable(e, &[]);
    for slot in [0, 4, 0x88, 0xa0, 0x128, 0x144, 0x148, 0x14c, 0x158] {
        e.register(VT_FN + slot, |_, _| ret(0));
    }
    e.register(0x00b7_1b90, |_, _| ret(0));
    let shader = obj(e, size, vt);
    set(e, shader + 0x28, count);
    let (first, table, len) = match size {
        0x160 => (0x8c, 0x0120_2230, 33),
        0x128 => (0x8c, 0x0120_22c0, 26),
        _ => (0x94, shader + 0x8c, 2),
    };
    if count != 0 {
        for offset in (first..size).step_by(4) {
            if offset % 12 != 0 || offset + 4 == size {
                let item = obj(e, 0x10, vt);
                set(e, item + 4, count);
                set(e, shader + offset, item);
            }
        }
        for i in 0..len {
            let pass = obj(e, 0x70, vt);
            set(e, pass + 0x64, count);
            set(e, table + i * 4, pass);
            if size == 0xec {
                set(e, 0x011f_dff8 + i * 4, pass);
            }
        }
    }
    shader
}

trait MaterialCases {
    fn compiling(self, size: u32) -> Diff;
    fn visiting(self, size: u32) -> Diff;
    fn releasing(self, size: u32, delete: bool) -> Diff;
    fn creating(self, size: u32, vt: u32) -> Diff;
    fn constructing(self, size: u32) -> Diff;
}
impl MaterialCases for Diff {
    fn compiling(self, size: u32) -> Diff {
        self.with_shader_doubles()
            .goes_by_address(&[0x00ec_61c0])
            .inputs(&[Input::Of(&[1, 2, 4, 5]), Input::Of(&[0, 1, 2])])
            .setup(move |e, c| {
                let shader = programs(e, size, c.word(1));
                set(e, 0x011f_91c0, c.word(0));
                vec![shader]
            })
    }
    fn visiting(self, size: u32) -> Diff {
        self.with_shader_doubles()
            .inputs(&[Input::Flag])
            .setup(move |e, c| {
                let shader = programs(e, size, 1);
                set(e, shader + 0x28, c.word(0));
                vec![shader]
            })
    }
    fn releasing(self, size: u32, delete: bool) -> Diff {
        self.with_shader_doubles()
            .family_with_doubles(&crt::CRT)
            .goes_by_address(&[0x00b7_9de0, 0x00be_0870])
            .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[2, 3])])
            .setup(move |e, c| {
                let shader = programs(e, size, c.word(0));
                gamebryo_heap(e, |_, _| ret(0), |_, _| ret(0));
                for addr in [0x00be_0870, 0x00b7_9de0, 0x00b7_9930, 0x00b6_6f20] {
                    e.register(addr, |_, _| ret(0));
                }
                if delete {
                    vec![shader, c.word(1)]
                } else {
                    vec![shader]
                }
            })
    }
    fn creating(self, size: u32, vt: u32) -> Diff {
        self.with_shader_doubles()
            .goes_by_address(&[0x00aa_13e0, 0x00aa_1420, 0x0040_1050, 0x00ee_88b0])
            .inputs(&[Input::Flag])
            .setup(move |e, c| {
                tile::constructor(e);
                let w = world(e);
                tile::declarations(e, w.renderer, vt, size, c.word(0) != 0);
                for slot in [0x144, 0x150] {
                    set(e, vt + slot, VT_FN + slot);
                    e.register(VT_FN + slot, |_, _| ret(0));
                }
                vec![]
            })
    }
    fn constructing(self, size: u32) -> Diff {
        self.with_shader_doubles()
            .inputs(&[Input::Flag, Input::Flag])
            .setup(move |e, c| {
                tile::constructor(e);
                loaders::stand_ins(e);
                // The pass globals the constructors clear (`011fd954`).
                e.map(0x011f_d000, 0x1000);
                let shader = e.mem.alloc(size);
                e.mem.write(shader, &vec![0x6b; size as usize]);
                set(e, shader + 0x28, 0);
                let mut args = vec![shader];
                for index in 0..if size == 0x160 { 1 } else { 2 } {
                    args.push(if c.word(index) == 0 {
                        0
                    } else {
                        loaders::counted(e, 2)
                    });
                }
                args
            })
    }
}

#[test]
fn reload_parallax() {
    Diff::new(entry!(0x00bc_c570, materials::reload_parallax(Ptr)))
        .visiting(0x160)
        .run()
        .assert_same();
}

#[test]
fn visit_parallax() {
    Diff::new(entry!(0x00bc_c6f0, materials::visit_parallax(Ptr)))
        .visiting(0x160)
        .run()
        .assert_same();
}

#[test]
fn parallax_vertices() {
    Diff::new(entry!(0x00bc_c750, materials::parallax_vertices(Ptr)))
        .compiling(0x160)
        .run()
        .assert_same();
}

#[test]
fn parallax_passes() {
    Diff::new(entry!(0x00bc_ce10, materials::parallax_passes(Ptr)))
        .visiting(0x160)
        .run()
        .assert_same();
}

#[test]
fn parallax_declaration() {
    Diff::new(entry!(0x00bc_d380, materials::parallax_declaration(Ptr, u32, u32) -> u32))
        .common()
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let s = e.mem.alloc(0x74);
            let g = e.mem.alloc(0xc0);
            set(e, g + 0xbc, c.word(0));
            set(e, s + 0x6c, 0x1212);
            set(e, s + 0x70, 0x3434);
            vec![s, g, 17]
        })
        .run()
        .assert_same();
}

#[test]
fn construct_parallax() {
    Diff::new(entry!(0x00bc_d390, materials::construct_parallax(Ptr, Ptr) -> Ptr))
        .constructing(0x160)
        .run()
        .assert_same();
}

#[test]
fn destroy_parallax() {
    Diff::new(entry!(0x00bc_d4a0, materials::destroy_parallax(Ptr)))
        .releasing(0x160, false)
        .run()
        .assert_same();
}

#[test]
fn reset_parallax() {
    Diff::new(entry!(0x00bc_d5d0, materials::reset_parallax(Ptr) -> bool))
        .releasing(0x160, false)
        .run()
        .assert_same();
}

#[test]
fn create_parallax() {
    Diff::new(entry!(0x00bc_d680, materials::create_parallax() -> Ptr))
        .creating(0x160, 0x010b_b7a8)
        .run()
        .assert_same();
}

#[test]
fn parallax_pixels() {
    Diff::new(entry!(0x00bc_d7c0, materials::parallax_pixels(Ptr)))
        .compiling(0x160)
        .run()
        .assert_same();
}

#[test]
fn delete_parallax() {
    Diff::new(entry!(0x00bc_e7d0, materials::delete_parallax(Ptr, u32) -> Ptr))
        .releasing(0x160, true)
        .run()
        .assert_same();
}

#[test]
fn visit_skin() {
    Diff::new(entry!(0x00bc_e8f0, materials::visit_skin(Ptr)))
        .visiting(0x128)
        .run()
        .assert_same();
}

#[test]
fn skin_vertices() {
    Diff::new(entry!(0x00bc_e950, materials::skin_vertices(Ptr)))
        .compiling(0x128)
        .run()
        .assert_same();
}

#[test]
fn skin_pixels() {
    Diff::new(entry!(0x00bc_f320, materials::skin_pixels(Ptr)))
        .compiling(0x128)
        .run()
        .assert_same();
}

#[test]
fn skin_passes() {
    Diff::new(entry!(0x00bc_f7c0, materials::skin_passes(Ptr)))
        .visiting(0x128)
        .run()
        .assert_same();
}

#[test]
fn construct_skin() {
    Diff::new(entry!(0x00bc_f7f0, materials::construct_skin(Ptr, Ptr, Ptr) -> Ptr))
        .constructing(0x128)
        .run()
        .assert_same();
}

#[test]
fn destroy_skin() {
    Diff::new(entry!(0x00bc_f920, materials::destroy_skin(Ptr)))
        .releasing(0x128, false)
        .run()
        .assert_same();
}

#[test]
fn reset_skin() {
    Diff::new(entry!(0x00bc_fa50, materials::reset_skin(Ptr) -> bool))
        .releasing(0x128, false)
        .run()
        .assert_same();
}

#[test]
fn create_skin() {
    Diff::new(entry!(0x00bc_fb00, materials::create_skin() -> Ptr))
        .creating(0x128, 0x010b_b980)
        .run()
        .assert_same();
}

#[test]
fn skin_declaration() {
    Diff::new(entry!(0x00bd_0420, materials::skin_declaration(Ptr, u32, u32) -> u32))
        .common()
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let s = e.mem.alloc(0x74);
            let g = e.mem.alloc(0xc0);
            set(e, g + 0xbc, c.word(0));
            set(e, s + 0x6c, 0x1212);
            set(e, s + 0x70, 0x3434);
            vec![s, g, 17]
        })
        .run()
        .assert_same();
}

#[test]
fn delete_skin() {
    Diff::new(entry!(0x00bd_0440, materials::delete_skin(Ptr, u32) -> Ptr))
        .releasing(0x128, true)
        .run()
        .assert_same();
}

#[test]
fn reload_hair() {
    Diff::new(entry!(0x00bd_0470, materials::reload_hair(Ptr)))
        .visiting(0xec)
        .run()
        .assert_same();
}

#[test]
fn load_hair() {
    Diff::new(entry!(0x00bd_0490, materials::load_hair(Ptr)))
        .visiting(0xec)
        .run()
        .assert_same();
}

#[test]
fn visit_hair() {
    Diff::new(entry!(0x00bd_04a0, materials::visit_hair(Ptr)))
        .visiting(0xec)
        .run()
        .assert_same();
}

#[test]
fn hair_vertices() {
    Diff::new(entry!(0x00bd_0540, materials::hair_vertices(Ptr)))
        .compiling(0xec)
        .run()
        .assert_same();
}

#[test]
fn hair_stages() {
    Diff::new(entry!(0x00bd_0ae0, materials::hair_stages(Ptr) -> bool))
        .with_shader_doubles()
        .family(&cell_refs::CELL_REFS)
        .goes_by_address(&[0x00e7_ecd0, 0x00ec_658f])
        .inputs(&[Input::Of(&[1, 2])])
        .setup(|e, c| {
            world(e);
            tile::pass_pool(e, 12, 8);
            set(e, 0x011f_91c0, c.word(0));
            e.register(0x00e8_04d0, |e, a| {
                let pass = e.mem.alloc(0x70);
                let array = e.mem.alloc(24);
                set(e, pass + 0x24, array);
                e.mem.set_u16(pass + 0x28, 6);
                set(e, a[0], pass);
                ret(0)
            });
            vec![e.mem.alloc(0xec)]
        })
        .run()
        .assert_same();
}

#[test]
fn hair_passes() {
    Diff::new(entry!(0x00bd_0cb0, materials::hair_passes(Ptr)))
        .visiting(0xec)
        .run()
        .assert_same();
}

#[test]
fn destroy_hair() {
    Diff::new(entry!(0x00bd_0ce0, materials::destroy_hair(Ptr)))
        .releasing(0xec, false)
        .run()
        .assert_same();
}

#[test]
fn hair_rtti() {
    Diff::new(entry!(0x00bd_0f60, materials::hair_rtti() -> Ptr))
        .common()
        .setup(|_, _| vec![])
        .run()
        .assert_same();
}

#[test]
fn reset_hair() {
    Diff::new(entry!(0x00bd_0f70, materials::reset_hair(Ptr) -> bool))
        .releasing(0xec, false)
        .run()
        .assert_same();
}

#[test]
fn hair_constants() {
    Diff::new(entry!(0x00bd_1090, materials::hair_constants(Ptr)))
        .common()
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
        .setup(|e, c| {
            loaders::counted_objects(e);
            e.map(0x011f_9000, 0x1000);
            let source = e.mem.alloc(0x8c);
            let shader = e.mem.alloc(0xec);
            for offset in [0x30, 0x34, 0x7c, 0x80, 0x84, 0x88] {
                let value = if c.word(0) & (1 << ((offset / 4) % 2)) != 0 {
                    loaders::counted(e, 3)
                } else {
                    0
                };
                let old = if c.word(1) == 0 {
                    loaders::counted(e, 1)
                } else {
                    value
                };
                set(e, source + offset, value);
                set(e, shader + offset, old);
            }
            set(e, 0x011f_9508, 1);
            set(e, 0x011f_954c, source);
            vec![shader]
        })
        .run()
        .assert_same();
}

#[test]
fn construct_hair() {
    Diff::new(entry!(0x00bd_12c0, materials::construct_hair(Ptr, Ptr, Ptr) -> Ptr))
        .constructing(0xec)
        .run()
        .assert_same();
}

#[test]
fn delete_hair() {
    Diff::new(entry!(0x00bd_1480, materials::delete_hair(Ptr, u32) -> Ptr))
        .releasing(0xec, true)
        .run()
        .assert_same();
}

#[test]
fn create_hair() {
    Diff::new(entry!(0x00bd_14b0, materials::create_hair() -> Ptr))
        .creating(0xec, 0x010b_bb50)
        .run()
        .assert_same();
}

#[test]
fn setup_geometry() {
    Diff::new(entry!(0x00bd_16d0, materials::setup_geometry(Ptr, u32) -> u32))
        .common()
        .goes_by_address(&[0x00a5_be90])
        .setup(|e, _| {
            super::d3d_system_desc_and_state_group::setup_sys(e);
            vec![e.mem.alloc(0x40), 0x8000]
        })
        .run()
        .assert_same();
}
