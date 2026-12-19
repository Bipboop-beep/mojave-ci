//! Pass selection, counting and accumulation hints against the lighting unit.

use super::{pointer_list, ret, set, vtable, ROUNDING_BY_THREAD, VT_FN};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::{cell_refs, dispatch, draw, render, scripts, shader};
use shader::passes_2x;

pub(super) fn append(e: &mut Engine, list: u32, kind: u32, n: u32) -> u32 {
    let pass = e.mem.alloc(0x10);
    e.mem.set_u16(pass + 4, kind as u16);
    e.mem.set_u8(pass + 9, n as u8);
    let size = e.mem.u32(list + 0x10);
    assert!(size < 32);
    let items = e.mem.u32(list + 4);
    set(e, items + 4 * size, pass);
    set(e, list + 0x10, size + 1);
    pass
}

pub(super) fn property(e: &mut Engine) -> u32 {
    let this = e.mem.alloc(0x108);
    for at in [0x3c, 0x40, 0x44, 0x48, 0x4c, 0x54] {
        let list = e.mem.alloc(0x14);
        let items = e.mem.alloc(32 * 4);
        set(e, list + 4, items);
        set(e, this + at, list);
    }
    e.register(0x00ba_9ee0, |e, a| ret(append(e, a[0], a[2], a[4])));
    e.register(0x0040_6d00, |e, a| {
        set(e, a[0], a[2]);
        ret(0)
    });
    this
}

fn light(e: &mut Engine, colour: f32) -> u32 {
    let light = e.mem.alloc(0x114);
    let data = e.mem.alloc(0xf0);
    set(e, light + 0xf8, data);
    e.mem.set_f32(data + 0xdc, colour);
    e.mem.set_f32(data + 0xe0, colour);
    light
}

pub(super) fn scene(e: &mut Engine, this: u32, n: u32) -> (u32, u32) {
    for page in [
        0x011f_4000,
        0x011a_d000,
        0x011f_9000,
        0x011f_d000,
        0x010a_9000,
        0x0120_0000,
        0x0120_2000,
    ] {
        e.map(page, 0x1000);
    }
    e.register(VT_FN + 0xec, |_, _| ret(0));
    let geometry = e.mem.alloc(0xc0);
    let state = e.mem.alloc(0x20);
    let data = e.mem.alloc(0x40);
    let texture = e.mem.alloc(4);
    set(e, this + 0xb4, texture);
    set(e, geometry + 0xb8, data);
    set(e, geometry + 0x9c, state);
    set(e, geometry + 0xa8, this);
    e.mem.set_f32(this + 0x28, 1.0);
    e.mem.set_f32(this + 0x2c, 1.0);
    let lights: Vec<_> = (0..n).map(|i| light(e, 0.25 + i as f32)).collect();
    pointer_list(e, this + 0x60, &lights);
    let primary = light(e, 0.75);
    e.register(0x0043_90c0, |e, a| {
        let same = (0..3).all(|i| e.mem.f32(a[0] + i * 4) == e.mem.f32(a[1] + i * 4));
        ret(u32::from(same))
    });
    e.register(0x00ba_8c30, |e, a| {
        set(e, a[0] + 0xc, 0);
        Ret::default()
    });
    e.register(0x00ba_8c00, |e, a| {
        let slots = e.mem.alloc(4 * a[1]);
        set(e, a[0] + 0xc, slots);
        Ret::default()
    });
    (geometry, primary)
}

pub(super) trait Lighting {
    fn lighting(self) -> Self;
    fn table(self, lights: usize, flags: usize) -> Self;
}

impl Lighting for Diff {
    fn lighting(self) -> Self {
        self.family(&shader::SHADER)
            .goes_by_address(&[0x00ba_9ee0])
            .goes_by_address(&[0x00ba_8c30, 0x00ba_8c00])
            .family(&draw::DRAW)
            .family(&dispatch::DISPATCH)
            .family(&leaf::LEAVES)
            .family(&cell_refs::CELL_REFS)
            .family(&render::RENDER)
            .family(&scripts::SCRIPTS)
            .control_words(ROUNDING_BY_THREAD)
    }

    fn table(self, lights: usize, flags: usize) -> Self {
        let mut inputs = vec![Input::Of(&[0x101, 2])];
        inputs.extend(vec![Input::Flag; flags]);
        self.family(&shader::SHADER)
            .goes_by_address(&[0x00ba_9ee0])
            .inputs(&inputs)
            .max_cases(1 << (flags + 1))
            .setup(move |e, c| {
                let this = property(e);
                let count = e.mem.alloc(8);
                set(e, count, 0x1234_ffff);
                set(e, count + 4, 0x9876_5401);
                let mut argv = vec![this, 0x7650];
                argv.extend_from_slice(&[0x1110, 0x2220, 0x3330][..lights]);
                argv.extend([count, c.word(0), count + 4]);
                argv.extend((1..=flags).map(|i| 0x2300 | c.word(i)));
                argv
            })
    }
}

#[test]
fn lighting_tables() {
    Diff::new(entry!(0x00bd_c030, passes_2x::add_extra_pass(Ptr, u32, Ptr, u8, Ptr, u8) -> u32))
        .table(0, 1)
        .run()
        .assert_same();
    Diff::new(entry!(0x00bd_c0d0, passes_2x::add_two_lights(Ptr,u32,u32,u32,Ptr,u8,Ptr,u8,u8,u8,u32,u8,u8,u8) -> u32))
        .table(2, 7).run().assert_same();
    Diff::new(entry!(0x00bd_c530, passes_2x::add_three_lights(Ptr,u32,u32,u32,u32,u32,u32,u32,u32,u32,u32,u32,u32,u32,u32) -> u32))
        .table(3, 7).run().assert_same();
    Diff::new(entry!(0x00bd_ca60, passes_2x::add_amb_diff_tex2_pass(Ptr,u32,u32,u32,u32,u32,u32,u32,u32,u32,u32,u32,u32,u32,u32) -> u32))
        .table(2, 8).run().assert_same();
    Diff::new(entry!(0x00bd_d050, passes_2x::add_amb_diff_tex_specular_pass(Ptr,u32,u32,u32,u32,u32,u32,u32,u32,u32,u32,u32,u32,u32) -> u32))
        .table(1, 8).run().assert_same();
    Diff::new(entry!(0x00bd_d520, passes_2x::add_amb_diff_tex_specular2_pass(Ptr,u32,u32,u32,u32,u32,u32,u32,u32,u32,u32,u32,u32,u32,u32) -> u32))
        .table(2, 8).run().assert_same();
    Diff::new(entry!(0x00bd_da20, passes_2x::add_diffuse_pt2_pass(Ptr,u32,u32,u32,u32,u32,u32,u32,u32,u32,u32,u32) -> u32))
        .table(2, 5).run().assert_same();
    Diff::new(entry!(0x00bd_dbc0, passes_2x::add_diffuse_pt3_pass(Ptr,u32,u32,u32,u32,u32,u32,u32,u32,u32,u32,u32,u32) -> u32))
        .table(3, 5).run().assert_same();
    Diff::new(entry!(0x00bd_de10, passes_2x::add_specular_pt2_pass(Ptr,u32,u32,u32,u32,u32,u32,u32,u32,u32,u32) -> u32))
        .table(2, 4).run().assert_same();
    Diff::new(entry!(0x00bd_dfb0, passes_2x::add_specular_pt3_pass(Ptr,u32,u32,u32,u32,u32,u32,u32,u32,u32,u32,u32) -> u32))
        .table(3, 4).run().assert_same();
}

#[test]
fn maps_and_hints() {
    Diff::new(entry!(0x00bd_bf60, passes_2x::add_envmap_pass(Ptr,u32,u32,u32,u32,u32,u32,u32,u32,u32) -> u32))
        .family(&shader::SHADER).goes_by_address(&[0x00ba_9ee0])
        .inputs(&[Input::Flag; 5])
        .setup(|e, c| {
            let count = e.mem.alloc(8);
            set(e, count + 4, 0x101);
            vec![property(e), 0xab10, 0x1230, c.word(0)*0x4560, count, c.word(1), count + 4, c.word(2), c.word(3), c.word(4)]
        }).run().assert_same();
    Diff::new(entry!(
        0x00bd_f650,
        passes_2x::add_depth_map_pass(Ptr, u32, u32, u32, u32)
    ))
    .family(&shader::SHADER)
    .goes_by_address(&[0x00ba_9ee0])
    .inputs(&[Input::Flag; 2])
    .setup(|e, c| {
        let acc = e.mem.alloc(0x1a4);
        set(e, acc + 0x1a0, 0x8180);
        vec![property(e), 0x9870, c.word(0), c.word(1), acc]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00bd_e170,
        passes_2x::add_local_map_pass(Ptr, u32, u8, u8)
    ))
    .family(&shader::SHADER)
    .goes_by_address(&[0x00ba_9ee0])
    .inputs(&[Input::Flag; 3])
    .setup(|e, c| {
        let this = property(e);
        if c.word(0) != 0 {
            let list = e.mem.u32(this + 0x48);
            append(e, list, 0x124, 0);
        }
        vec![this, 0x9870, c.word(1), c.word(2)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00bd_f6c0,
        passes_2x::add_hinted_pass(Ptr, u32, u8)
    ))
    .family(&shader::SHADER)
    .goes_by_address(&[0x00ba_9ee0])
    .inputs(&[
        Input::Of(&[0, 0x4000, 0x0400_0000]),
        Input::Of(&[0, 2, 4, 0x20_0000]),
        Input::Of(&[0, 1, 0x200]),
        Input::Flag,
    ])
    .setup(|e, c| {
        let this = property(e);
        let geom = e.mem.alloc(0xa0);
        set(e, this + 0x20, c.word(0));
        set(e, this + 0x24, c.word(1));
        if c.word(2) != 0 {
            let data = e.mem.alloc(0x20);
            set(e, geom + 0x9c, data);
            set(e, data + 0x18, c.word(2));
        }
        vec![this, geom, c.word(3)]
    })
    .run()
    .assert_same();
}

#[test]
fn texture_and_material() {
    Diff::new(entry!(0x00bd_dd80, passes_2x::add_texture_pass(Ptr,u32,u32,u32,u32,u32,u32,u32,u32,u32,u32,u32,u32,u32) -> u32))
        .family(&shader::SHADER).goes_by_address(&[0x00ba_9ee0]).inputs(&[Input::Flag; 5])
        .setup(|e,c| {
            let geometry = e.mem.alloc(0xc0);
            let count = e.mem.alloc(8);
            set(e,count+4,1);
            vec![property(e),geometry,0x3460,count,c.word(0),count+4,c.word(1),0x71,c.word(2),c.word(3),0xac,0xb3,c.word(4),0xd7]
        }).run().assert_same();
    Diff::new(entry!(0x00bd_e1d0, passes_2x::add_amb_diff_tex_pass(Ptr,u32,u32,u32,u32,u32,u32,u32,u32,u32,u32,u32,u32,u32,u32,u32,u32) -> u32))
        .lighting().inputs(&[Input::Of(&[0,1,2,3,4,5,6,7]),Input::Flag,Input::Flag,Input::Flag,Input::Flag,Input::Flag,Input::Flag,Input::Flag,Input::Flag])
        .setup(|e,c| {
            let this=property(e);
            let (geom,primary)=scene(e,this,0);
            let count=e.mem.alloc(8);
            set(e,count+4,1);
            e.mem.set_u8(0x011a_d80d, (c.word(0)&1) as u8);
            set(e,this+0x24,(c.word(0)&6)<<1 | 0x20);
            e.mem.set_f32(this+0x28,if c.word(0)==3 {0.25} else {1.0});
            vec![this,geom,primary,count,c.word(1),count+4,c.word(2),c.word(3),c.word(4),0x17,c.word(5),c.word(6),c.word(7),c.word(8),c.word(0)&2,c.word(0)&4,0x91]
        }).run().assert_same();
}

#[test]
fn specular_lights() {
    Diff::new(entry!(0x00bd_ef40, passes_2x::add_specular_pass(Ptr,u32,u32,u32,u32,u32,u32,u32,u32,u32,u32,u32) -> u32))
        .lighting().inputs(&[Input::Flag; 8])
        .setup(|e,c| {
            let this=property(e);
            let (geom,primary)=scene(e,this,0);
            let count=e.mem.alloc(8);
            set(e,count+4,1);
            let data=e.mem.u32(primary+0xf8);
            e.mem.set_f32(data+0xdc,c.word(0) as f32);
            e.mem.set_u8(primary+0xf4,c.word(1) as u8);
            vec![this,geom,primary,count,c.word(2),count+4,c.word(3),0,c.word(4),c.word(5),c.word(6),c.word(7)]
        }).run().assert_same();
    let report = Diff::new(entry!(0x00bd_e9b0, passes_2x::add_amb_diff_tex_specular10_pass(Ptr,u32,u32,u32,u32,u32,u32,u32,u32,u32,u32) -> u32))
        .lighting().inputs(&[Input::Of(&[0,2,4,8]),Input::Flag,Input::Flag,Input::Flag,Input::Flag,Input::Flag,Input::Of(&[1,2])])
        .setup(|e,c| {
            let this=property(e);
            let (geom,primary)=scene(e,this,c.word(0));
            let count=e.mem.alloc(8);
            set(e,count+4,1);
            e.mem.set_u8(0x011a_d80d,c.word(5) as u8);
            set(e,this+0x24,0x20);
            vec![this,geom,primary,count,c.word(6),count+4,c.word(1),c.word(2),c.word(3),c.word(4),c.word(5)]
        }).run();
    report.assert_same();
    assert!(report.direct_calls > report.runs * 2);
}

#[test]
fn get_render_passes() {
    let report = Diff::new(entry!(
        0x00bd_f790,
        passes_2x::get_render_passes(Ptr, u32, u32, u32, u32, u32, u32)
    ))
    .lighting()
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]),
        Input::Of(&[0, 1, 2, 5]),
    ])
    .setup(|e, c| {
        let this = property(e);
        let (geom, primary) = scene(e, this, c.word(1));
        let count = e.mem.alloc(4);
        let acc = e.mem.alloc(0x200);
        let obj = e.mem.alloc(0x200);
        set(e, acc + 0x194, obj);
        set(e, obj + 0xe0, primary);
        set(e, 0x011f_95ec, acc);
        set(e, 0x010a_91d4, 15);
        let (flags, mask, kind, rtti) = match c.word(0) {
            0 => (0x8000, 1, 0, 0),
            1 => (0, 5, 0, 0x0120_24c8),
            2 => {
                set(e, acc + 0x34, 2);
                (0, 1, 0, 0)
            }
            3 => (0x800, 7, 3, 0x0120_0788),
            4 => (0x800, 6, 0, 0),
            5 => (0x81, 15, 0, 0),
            6 => (0x4000, 7, 0, 0),
            7 => {
                e.mem.set_f32(this + 0x2c, 0.75);
                (0x200, 3, 0, 0)
            }
            8 => {
                set(e, 0x011f_91c0, 3);
                set(e, 0x011f_91d8, 0x30);
                set(e, 0x011f_95e4, 1);
                e.mem.set_f32(0x011f_d890, 1.75);
                let shadow = light(e, 0.5);
                e.mem.set_u8(shadow + 0xec, 1);
                pointer_list(e, this + 0x60, &[shadow, primary]);
                (2, 1, 0, 0)
            }
            9 => {
                set(e, this + 0x24, 0x40);
                (0x400, 7, 3, 0)
            }
            10 => {
                let extra = e.mem.alloc(0x70);
                set(e, this + 0xdc, extra);
                set(e, extra + 0x6c, 1);
                (0x800, 6, 0, 0)
            }
            11 => {
                e.mem.set_f32(this + 0x34, 8.0);
                e.mem.set_f32(0x011f_9468, 8.0);
                (0x20081, 8, 0, 0)
            }
            _ => (0x100000, 1, 0, 0),
        };
        set(e, this + 0x20, flags);
        let vt = vtable(e, &[]);
        set(e, this, vt);
        e.register_double(VT_FN + 8, move |_, _| ret(rtti));
        e.register(VT_FN + 0x114, |_, _| Ret::default());
        {
            let helper = 0x00bd_f3e0;
            e.register_double(helper, move |e, a| {
                let list = e.mem.u32(a[0] + 0x3c);
                append(e, list, helper, 0);
                Ret::default()
            });
        }
        vec![this, geom, mask, count, kind, acc, 1]
    })
    .run();
    report.assert_same();
    assert!(report.direct_calls > 3 * report.runs);
}
