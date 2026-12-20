//! Shader, material and alpha property construction and attachment.
use super::{obj, ret, set, sky_property::stand_ins, vtable, Common, VT_FN};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::shader::shader_data as data;

const KINDS: Input = Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, u32::MAX]);
const EXTERNAL: &[u32] = &[
    0x00b7_1720,
    0x00aa_13e0,
    0x00bc_37b0,
    0x00c0_5880,
    0x0040_37f0,
    0x0043_9410,
    0x00a7_5650,
    0x00a5_c200,
];

fn world(e: &mut Engine, kind: u32) -> (u32, u32, u32) {
    stand_ins(e);
    e.register(0x00b7_1720, |_, a| ret(a[0]));
    e.map(0x010a_d000, 0x1000);
    for slot in [0x98, 0xd0, 0xe4] {
        set(e, 0x010a_dea8 + slot, VT_FN + slot);
    }
    for page in [
        0x011f_4000,
        0x0101_7000,
        0x0101_2000,
        0x0109_b000,
        0x011a_e000,
    ] {
        e.map(page, 0x1000);
    }
    for i in 0..10 {
        set(e, 0x011a_e5a8 + 4 * i, 0x100 + 7 * i);
    }
    for i in 0..3 {
        set(e, 0x011f_4998 + i * 4, 0x3e01_0000 + (i << 21));
    }
    set(e, 0x0101_2054, 0xbf80_0000);
    set(e, 0x0101_7b78, 0x7f80_0021);
    set(e, 0x0101_e570, 0x4140_0000);
    let vt = vtable(e, &[]);
    let base = e.mem.alloc(0xb8);
    let geom = obj(e, 0xc0, vt);
    let prop = obj(e, 0x150, vt);
    set(e, base, kind);
    set(e, base + 0xb4, 2);
    set(e, base + 0x90, 6);
    set(e, base + 0x8c, 0x7f80_0005);
    set(e, prop + 0x38, 0x1234);
    for i in 0..4 {
        set(e, base + 0x78 + i * 4, 0x3f00_3123 + i * 37);
        set(e, base + 0x98 + i * 4, 0x7f80_0001 + i * 13);
    }
    set(e, prop + 0x74, 0xbf80_0000);
    set(e, prop + 0x78, 0x7f80_0001);
    e.register(VT_FN + 0x18, |_, a| ret(a[0]));
    for slot in [0x98, 0xd0, 0xe4] {
        e.register(VT_FN + slot, |_, _| ret(0));
    }
    e.register(0x0043_9410, |e, a| {
        set(e, a[0] + 0x28, a[1]);
        ret(0)
    });
    e.register(0x00b6_6700, |e, a| {
        set(e, a[0] + 0xe0, a[1]);
        ret(0)
    });
    for (addr, ty) in [
        (0x00b6_6f50, [8, 12, 7][(kind % 3) as usize]),
        (0x00b6_abb0, 4),
        (0x00bc_37b0, 0x16),
        (0x00bb_7c30, 0x13),
        (0x00c0_5880, 11),
    ] {
        e.register_double(addr, move |e, a| {
            set(e, a[0], vt);
            set(e, a[0] + 0x1c, ty);
            ret(a[0])
        });
    }
    e.register(0x00a7_5650, |e, a| {
        set(e, a[0] + 0x44, u32::MAX - 2);
        ret(a[0])
    });
    e.register(0x00a5_c200, |_, a| ret(a[0]));
    (base, geom, prop)
}

fn textures(e: &mut Engine, base: u32, mode: u32) -> u32 {
    if mode == 0 {
        return 0;
    }
    let vt = vtable(e, &[]);
    let set_obj = obj(e, 0x20, vt);
    set(e, set_obj + 4, 3);
    set(e, base + 0xa8, set_obj);
    let handle = e.mem.alloc(16) + 8;
    set(e, handle - 8, 2);
    e.register_double(VT_FN + 0x8c, move |_, _| {
        ret(if mode == 1 { 0 } else { handle })
    });
    e.register(0x00a5_b690, |_, a| ret(a[0]));
    e.register_double(VT_FN + 0x90, move |e, a| {
        if a[1] != 0 {
            let record = e.mem.alloc(0x20);
            let texture = obj(e, 0x28, vt);
            set(e, texture + 4, 1 + (a[1] & 1));
            set(e, texture + 0x24, record);
            set(e, record + 0x18, [0, 5, 6, 4, 7, 5][a[1] as usize]);
            set(e, a[2], texture);
        }
        ret(0)
    });
    set_obj
}

#[test]
fn defaults_and_factory() {
    Diff::new(entry!(0x00ba_f3c0, data::construct(Ptr)))
        .with_shader_doubles()
        .setup(|e, _| {
            let (base, _, _) = world(e, 0);
            for i in (0..0xb8).step_by(4) {
                set(e, base + i, 0x6b6b_6b6b);
            }
            vec![base]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_f120,data::new_property(Ptr)->u32))
        .with_shader_doubles()
        .goes_by_address(EXTERNAL)
        .inputs(&[KINDS, Input::Flag])
        .setup(|e, c| {
            let (base, _, _) = world(e, c.word(0));
            if c.word(1) == 0 {
                e.register(0x00aa_13e0, |_, _| ret(0));
            }
            vec![base]
        })
        .run()
        .assert_same();
}

#[test]
fn texture_formats_and_flags() {
    Diff::new(entry!(0x00ba_f580, data::texture_alpha(Ptr)))
        .with_shader_doubles()
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let (base, _, _) = world(e, 0);
            textures(e, base, c.word(0));
            vec![base]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_f640, data::flags(Ptr, u32, u32)))
        .with_shader_doubles()
        .inputs(&[
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, u32::MAX, 0x5555_5555, 0xaaaa_aaaa]),
            Input::Of(&[0, u32::MAX]),
            Input::Flag,
        ])
        .setup(|e, c| {
            let (base, geom, prop) = world(e, c.word(0));
            for (index, off) in [
                0x4d, 0x88, 0x30, 0xac, 0x6c, 0x6d, 0x4e, 0x57, 0x5c, 0x4f, 0x50, 0x56, 0x55, 0x52,
                0x53, 0x54, 0x94, 0xad, 0x89, 0x8a, 0x51,
            ]
            .into_iter()
            .enumerate()
            {
                e.mem
                    .set_u8(base + off, u8::from(c.word(1) & (1 << index) != 0));
            }
            if c.word(3) == 0 {
                e.register(VT_FN + 0x18, |_, _| ret(0));
            }
            set(e, geom + 0xbc, c.word(1));
            set(e, prop + 0x20, c.word(2));
            set(e, prop + 0x24, c.word(2));
            vec![base, prop, geom]
        })
        .run()
        .assert_same();
}

#[test]
fn names_clamps_and_falloff() {
    Diff::new(entry!(0x00ba_fd50, data::sky(Ptr, u32)))
        .with_names_clamps_and_falloff()
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_faf0, data::set_unlit_values(Ptr, u32)))
        .with_names_clamps_and_falloff()
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_fc00, data::tile(Ptr, u32)))
        .with_names_clamps_and_falloff()
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_fcb0, data::water(Ptr, u32)))
        .with_names_clamps_and_falloff()
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_fa80, data::texture_set(Ptr, u32)))
        .with_names_clamps_and_falloff()
        .run()
        .assert_same();
}

#[test]
fn lighting_and_material_controllers() {
    Diff::new(entry!(0x00ba_f520, data::lighting(Ptr, u32)))
        .with_lighting_and_material_controllers()
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_fe10, data::add_material(Ptr, u32)))
        .with_lighting_and_material_controllers()
        .run()
        .assert_same();
}

#[test]
fn alpha_and_conversion() {
    Diff::new(entry!(0x00ba_ff20, data::add_alpha(Ptr, u32)))
        .with_shader_doubles()
        .goes_by_address(EXTERNAL)
        .inputs(&[Input::Flag; 3])
        .setup(|e, c| {
            let (base, geom, _) = world(e, 0);
            set(e, base + 0x38, c.word(0));
            set(e, base + 0x44, c.word(1));
            set(e, base + 0x57, c.word(2));
            set(e, base + 0x3c, 3);
            set(e, base + 0x40, 9);
            set(e, base + 0x48, 6);
            set(e, base + 0x4c, 0xd3);
            vec![base, geom]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_0040, data::add_shader(Ptr, u32)))
        .with_shader_doubles()
        .goes_by_address(EXTERNAL)
        .inputs(&[KINDS])
        .setup(|e, c| {
            let (base, geom, _) = world(e, c.word(0));
            vec![base, geom]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_0180, data::convert_geometry(Ptr, u32, u8)))
        .with_shader_doubles()
        .goes_by_address(EXTERNAL)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 0x80])])
        .setup(|e, c| {
            let (base, geom, _) = world(e, 1);
            textures(e, base, 2);
            set(e, base + 0x44, 1);
            vec![base, geom, c.word(0)]
        })
        .run()
        .assert_same();
}

trait Fixtures {
    fn with_names_clamps_and_falloff(self) -> Diff;
    fn with_lighting_and_material_controllers(self) -> Diff;
}
impl Fixtures for Diff {
    fn with_names_clamps_and_falloff(self) -> Diff {
        self.with_shader_doubles()
            .goes_by_address(EXTERNAL)
            .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2])])
            .setup(|e, c| {
                let (base, geom, prop) = world(e, 0);
                let set_obj = textures(e, base, c.word(0));
                set(e, geom + 4, 1);
                set(e, prop + 0xa4, [0, geom, set_obj][c.word(1) as usize]);
                vec![base, prop]
            })
    }
    fn with_lighting_and_material_controllers(self) -> Diff {
        self.with_shader_doubles()
            .goes_by_address(EXTERNAL)
            .inputs(&[Input::Flag, Input::Flag])
            .setup(|e, c| {
                let (base, geom, prop) = world(e, 0);
                for i in (4..=0x24).step_by(4) {
                    set(e, base + i, 0x7f80_0041 + i);
                }
                for i in [0x58, 0x60, 0x70, 0x74] {
                    set(e, base + i, 0x7f80_0081 + i);
                }
                for (i, off) in [0x28, 0x2c, 0x30, 0x34, 0x64, 0x68].into_iter().enumerate() {
                    if c.word(i % 2) != 0 {
                        set(e, base + off, geom);
                    }
                }
                vec![base, prop]
            })
    }
}
