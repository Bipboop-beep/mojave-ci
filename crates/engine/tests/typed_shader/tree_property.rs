//! Wind data, textures, pass lists and the shader properties that share them.
use super::{
    bs_shader::{counted, interlocked},
    obj, passes_2x, ret, set,
    unlit::Fixtures,
    vtable, Common, ROUNDING_BY_THREAD, VT_FN,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::shader::tree_property as tree;

pub(super) fn property(e: &mut Engine, mode: u32) -> u32 {
    interlocked(e);
    let vt = vtable(e, &[]);
    let this = obj(e, 0x108, vt);
    e.mem.write(this + 4, &[0x6b; 0x104]);
    for offset in [0x7c, 0x84, 0x88, 0x104] {
        let member = if mode == 0 { 0 } else { counted(e, mode) };
        if member != 0 {
            set(e, member + 8, 0xAB00 + offset);
            set(e, member + 12, 0xedab_8032 + offset);
        }
        set(e, this + offset, member);
    }
    e.register(VT_FN + 0x11c, |e, a| ret(e.mem.u32(a[0] + 0x104)));
    e.register(VT_FN + 0xfc, |e, a| ret(e.mem.u32(a[0] + 0x88)));
    e.register(VT_FN + 0xcc, |e, a| ret(e.mem.u32(a[0] + 0x84)));
    e.register(VT_FN + 0xf8, |_, _| ret(0x1234_abcd));
    e.map(0x010b_9000, 0x1000);
    set(e, 0x010b_9700 + 0xdc, VT_FN + 0xdc);
    e.register(VT_FN + 0xdc, |e, a| {
        set(e, a[0] + 0x7c, a[1]);
        ret(0)
    });
    e.map(0x011f_4000, 0x1000);
    set(e, 0x011f_4400, 7);
    e.register(0x00aa_13e0, |e, a| ret(e.mem.alloc(a[0])));
    e.register(0x00aa_3e40, |e, a| {
        let data = e.mem.alloc(a[1]);
        e.mem.write(data, &vec![0xab; a[1] as usize]);
        ret(data)
    });
    e.register(0x00ec_61c0, |e, a| {
        e.mem.write(a[0], &vec![a[1] as u8; a[2] as usize]);
        ret(a[0])
    });
    for addr in [
        0x00aa_4060,
        0x00aa_1460,
        0x00b6_6f50,
        0x00b6_7380,
        0x00b6_65d0,
        0x00b7_02b0,
        0x00b7_1720,
        0x00b7_1410,
        0x00b6_90d0,
        0x00a5_a040,
        0x00bb_39e0,
    ] {
        e.register(addr, |_, _| Ret::default());
    }
    this
}

pub(super) trait Property {
    fn tree(self) -> Self;
    fn with_members(self) -> Self;
    fn with_branch_viewer_strings(self) -> Self;
    fn with_wind_update(self) -> Self;
    fn with_clamp_modes(self) -> Self;
    fn with_create_wind(self) -> Self;
    fn with_delete_properties(self) -> Self;
    fn with_delete_buffers(self) -> Self;
    fn with_clone_properties(self) -> Self;
    fn with_textures_present(self) -> Self;
    fn with_vertex_streams(self) -> Self;
}
impl Property for Diff {
    fn tree(self) -> Self {
        self.with_shader_doubles().goes_by_address(&[
            0x00aa_13e0,
            0x00aa_1460,
            0x00ec_61c0,
            0x00b7_1720,
            0x00b7_1410,
            0x00a5_a040,
            0x00bb_39e0,
        ])
    }
    fn with_members(self) -> Self {
        self.tree().inputs(&[Input::Of(&[0, 1, 2])]).setup(|e, c| {
            let this = property(e, c.word(0));
            vec![this]
        })
    }
    fn with_branch_viewer_strings(self) -> Self {
        self.tree().inputs(&[Input::Of(&[0, 1, 2])]).setup(|e, c| {
            let this = property(e, c.word(0));
            vec![this, e.mem.alloc(16)]
        })
    }
    fn with_wind_update(self) -> Self {
        self.tree().inputs(&[Input::Of(&[0, 1, 2])]).setup(|e, c| {
            let this = property(e, c.word(0));
            vec![this, 0x0123_4567, 0x0012_8001]
        })
    }
    fn with_clamp_modes(self) -> Self {
        self.tree().inputs(&[Input::Of(&[0, 3, 4])]).setup(|e, c| {
            let this = property(e, c.word(0));
            vec![this, c.word(0)]
        })
    }
    fn with_create_wind(self) -> Self {
        self.tree().inputs(&[Input::Of(&[0, 1, 2])]).setup(|e, c| {
            let this = property(e, c.word(0));
            let wind = e.mem.u32(this + 0x84);
            vec![this, wind]
        })
    }
    fn with_delete_properties(self) -> Self {
        self.tree()
            .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[2, 3])])
            .setup(|e, c| {
                let this = property(e, c.word(0));
                vec![this, c.word(1)]
            })
    }
    fn with_delete_buffers(self) -> Self {
        self.tree().inputs(&[Input::Flag; 3]).setup(|e, c| {
            let this = property(e, c.word(0));
            let block = if c.word(0) == 0 {
                0
            } else {
                e.mem.alloc(0x300)
            };
            set(e, this + 8, block);
            e.mem.set_u16(this + 12, c.word(1) as u16);
            vec![this, c.word(2)]
        })
    }
    fn with_clone_properties(self) -> Self {
        self.tree().inputs(&[Input::Flag; 2]).setup(|e, c| {
            let this = property(e, c.word(0));
            if c.word(1) == 0 {
                e.register(0x00aa_13e0, |_, _| ret(0));
            }
            vec![this, e.mem.alloc(16)]
        })
    }
    fn with_textures_present(self) -> Self {
        self.tree()
            .inputs(&[Input::Flag, Input::Flag, Input::Of(&[0x1000, 0xffff_ff64])])
            .setup(|e, c| {
                let this = property(e, c.word(0));
                let first = e.mem.alloc(4);
                let second = e.mem.alloc(4);
                set(e, this + 0xac, first);
                set(e, this + 0xb0, second);
                set(e, first, c.word(0));
                set(e, second, c.word(1));
                vec![this, c.word(2), 0x20, 0x40]
            })
    }
    fn with_vertex_streams(self) -> Self {
        self.tree()
            .goes_by_address(&[
                0x00a7_2bb0,
                0x00a7_2ca0,
                0x00a7_26a0,
                0x00a5_d3a0,
                0x0040_1050,
            ])
            .inputs(&[Input::Of(&[0, 2, 3, 4]), Input::Flag])
            .setup(|e, c| {
                let vt = vtable(e, &[]);
                let this = obj(e, 0x108, vt);
                e.register(0x00aa_13e0, |e, a| ret(e.mem.alloc(a[0])));
                let geometry = e.mem.alloc(0xc0);
                let data = e.mem.alloc(16);
                set(e, geometry + 0xb8, data);
                e.mem.set_u16(data + 8, c.word(0) as u16);
                e.register(0x00a5_d3a0, |_, a| ret(a[0]));
                e.register(0x0040_1050, |_, _| ret(0));
                e.register(0x00aa_3e40, |e, a| ret(e.mem.alloc(a[1])));
                for addr in [0x00a7_2bb0, 0x00a7_2ca0, 0x00a7_26a0] {
                    e.register(addr, |_, _| ret(1));
                }
                if c.word(1) == 0 {
                    e.register(0x00aa_13e0, |_, _| ret(0));
                }
                for slot in [0x120, 0xd0] {
                    e.register(VT_FN + slot, |e, _| ret(e.mem.alloc(64)));
                }
                e.register(VT_FN + 0xd4, |_, _| ret(3));
                e.register_double(VT_FN + 0x124, move |e, _| {
                    e.mem.set_u16(data + 8, 2);
                    ret(0x10003)
                });
                vec![this, if c.word(0) == 0 { 0 } else { geometry }]
            })
    }
}

#[test]
fn translate_in_range() {
    Diff::new(entry!(0x00bb_2fc0,tree::translate_wind(u32, f32, f32) -> bool))
        .common()
        .control_words(ROUNDING_BY_THREAD)
        .goes_by_address(&[0x00ee_6e04, 0x00ee_6dd4])
        .inputs(&[
            Input::Of(&[0, 3, 4, u32::MAX]),
            Input::Of(&[0x3f90_1234, 0x7f80_0001]),
        ])
        .setup(|e, c| {
            e.map(0x0120_0000, 0x1000);
            e.register(0x00ee_6e04, |e, a| {
                set(e, a[0] + 48, a[1]);
                set(e, a[0] + 52, a[2]);
                ret(a[0])
            });
            e.register(0x00ee_6dd4, |e, a| {
                let x = e.mem.u32(a[1] + 48);
                let y = e.mem.u32(a[1] + 52);
                set(e, a[0] + 12, x);
                set(e, a[0] + 28, y);
                set(e, a[0] + 48, 0);
                set(e, a[0] + 52, 0);
                ret(a[0])
            });
            vec![c.word(0), c.word(1), 0xc021_2345]
        })
        .run()
        .assert_same();
}

#[test]
fn members() {
    Diff::new(entry!(0x00bb_35a0,tree::wind_rtti(Ptr) -> Ptr))
        .with_members()
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_36a0,tree::textured_rtti(Ptr) -> Ptr))
        .with_members()
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_3c60,tree::leaf_rtti(Ptr) -> Ptr))
        .with_members()
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_40b0,tree::billboard_rtti(Ptr) -> Ptr))
        .with_members()
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_3c70,tree::level(Ptr) -> u16))
        .with_members()
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_3730,tree::texture(Ptr) -> u32))
        .with_members()
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_36c0,tree::wind(Ptr) -> u32))
        .with_members()
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_3210,tree::branch_wind(Ptr) -> u32))
        .with_members()
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_3220,tree::branch_vertices(Ptr) -> u32))
        .with_members()
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_3240,tree::branch_count(Ptr) -> u32))
        .with_members()
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_36d0,tree::vertices(Ptr) -> u32))
        .with_members()
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_36f0,tree::vertex_count(Ptr) -> u32))
        .with_members()
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_3c90,tree::angles(Ptr) -> u32))
        .with_members()
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_3c80,tree::leaf_data(Ptr) -> u32))
        .with_members()
        .run()
        .assert_same();
}

#[test]
fn viewer_strings() {
    Diff::new(entry!(0x00bb_3940, tree::leaf_strings(Ptr, u32)))
        .with_viewer_strings(0x00b7_1450)
        .goes_by_address(&[0x0096_ad30])
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_3390, tree::textured_strings(Ptr, u32)))
        .with_viewer_strings(0x00b7_1450)
        .run()
        .assert_same();
}

#[test]
fn branch_viewer_strings() {
    Diff::new(entry!(0x00bb_3380, tree::wind_strings(Ptr, u32)))
        .with_branch_viewer_strings()
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_30a0, tree::branch_strings(Ptr, u32)))
        .with_branch_viewer_strings()
        .run()
        .assert_same();
}

#[test]
fn wind_update() {
    Diff::new(entry!(
        0x00bb_3260,
        tree::set_branch_vertices(Ptr, u32, u32)
    ))
    .with_wind_update()
    .run()
    .assert_same();
    Diff::new(entry!(0x00bb_3710, tree::set_vertices(Ptr, u32, u32)))
        .with_wind_update()
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_3cb0, tree::set_angles(Ptr, u32, u32)))
        .with_wind_update()
        .run()
        .assert_same();
}

#[test]
fn clamp_modes() {
    Diff::new(entry!(0x00bb_33a0, tree::invert_clamp(Ptr, u32)))
        .with_clamp_modes()
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_36b0, tree::set_clamp(Ptr, u32)))
        .with_clamp_modes()
        .run()
        .assert_same();
}

#[test]
fn texture_replacement() {
    Diff::new(entry!(0x00bb_3740, tree::set_texture(Ptr, u32)))
        .tree()
        .inputs(&[Input::Of(&[0, 1, 2]); 2])
        .setup(|e, c| {
            let this = property(e, c.word(0));
            let new = match c.word(1) {
                0 => 0,
                1 => e.mem.u32(this + 0x7c),
                _ => counted(e, 2),
            };
            vec![this, new]
        })
        .run()
        .assert_same();
}

#[test]
fn create_wind() {
    Diff::new(entry!(0x00bb_3070,tree::construct_branch(Ptr, u32) -> Ptr))
        .with_create_wind()
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_3500,tree::construct_wind(Ptr, u32) -> Ptr))
        .with_create_wind()
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_3660,tree::construct_textured(Ptr, u32) -> Ptr))
        .with_create_wind()
        .run()
        .assert_same();
}

#[test]
fn create_leaf() {
    Diff::new(entry!(0x00bb_3ba0,tree::construct_leaf(Ptr, u16, u32, u32) -> Ptr))
        .tree()
        .inputs(&[Input::Flag; 2])
        .setup(|e, c| {
            let this = property(e, c.word(0));
            let second = if c.word(1) == 0 { 0 } else { counted(e, 2) };
            vec![this, 0x8123, e.mem.u32(this + 0x84), second]
        })
        .run()
        .assert_same();
}

#[test]
fn construct_buffers() {
    Diff::new(entry!(0x00bb_33c0,tree::construct_vertices(Ptr) -> Ptr))
        .with_members()
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_3950,tree::construct_angles(Ptr) -> Ptr))
        .with_members()
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_4080,tree::construct_billboard(Ptr) -> Ptr))
        .with_members()
        .run()
        .assert_same();
}

#[test]
fn destruct_properties() {
    Diff::new(entry!(0x00bb_35b0, tree::destroy_wind(Ptr)))
        .with_members()
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_3790, tree::destroy_textured(Ptr)))
        .with_members()
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_3cd0, tree::destroy_leaf(Ptr)))
        .with_members()
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_40c0, tree::destroy_billboard(Ptr)))
        .with_members()
        .run()
        .assert_same();
}

#[test]
fn delete_properties() {
    Diff::new(entry!(0x00bb_38e0,tree::delete_wind(Ptr, u32) -> Ptr))
        .with_delete_properties()
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_3140,tree::delete_branch(Ptr, u32) -> Ptr))
        .with_delete_properties()
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_3910,tree::delete_textured(Ptr, u32) -> Ptr))
        .with_delete_properties()
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_3ee0,tree::delete_leaf(Ptr, u32) -> Ptr))
        .with_delete_properties()
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_4470,tree::delete_billboard(Ptr, u32) -> Ptr))
        .with_delete_properties()
        .run()
        .assert_same();
}

#[test]
fn delete_buffers() {
    Diff::new(entry!(0x00bb_3470,tree::delete_vertices(Ptr, u32) -> Ptr))
        .with_delete_buffers()
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_3b10,tree::delete_angles(Ptr, u32) -> Ptr))
        .with_delete_buffers()
        .run()
        .assert_same();
}

#[test]
fn make_or_clone_branch() {
    Diff::new(entry!(0x00bb_30b0,tree::make_branch(Ptr) -> u32))
        .tree()
        .inputs(&[Input::Flag; 2])
        .setup(|e, c| {
            let this = property(e, c.word(0));
            if c.word(1) == 0 {
                e.register(0x00aa_13e0, |_, _| ret(0));
            }
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn clone_properties() {
    Diff::new(entry!(0x00bb_3170,tree::clone_branch(Ptr, Ptr) -> Ptr))
        .with_clone_properties()
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_4140,tree::clone_billboard(Ptr, u32) -> u32))
        .with_clone_properties()
        .run()
        .assert_same();
}

#[test]
fn copy_leaf_members() {
    Diff::new(entry!(0x00bb_3d80, tree::copy_leaf(Ptr, Ptr, Ptr)))
        .tree()
        .inputs(&[Input::Of(&[0, 1, 2]); 2])
        .setup(|e, c| {
            let this = property(e, c.word(0));
            let other = property(e, c.word(1));
            vec![this, other, e.mem.alloc(16)]
        })
        .run()
        .assert_same();
}

#[test]
fn make_leaf() {
    Diff::new(entry!(0x00bb_3e30,tree::make_leaf(Ptr) -> u32))
        .tree()
        .expect_stops(|c| c.word(1) == 0)
        .inputs(&[Input::Flag; 2])
        .setup(|e, c| {
            let this = property(e, c.word(0));
            if c.word(1) == 0 {
                e.register(0x00aa_13e0, |_, _| ret(0));
            }
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn clone_leaf() {
    Diff::new(entry!(0x00bb_3f10,tree::clone_leaf(Ptr, Ptr) -> Ptr))
        .tree()
        .expect_stops(|c| c.word(1) == 0)
        .inputs(&[Input::Flag; 2])
        .setup(|e, c| {
            let this = property(e, c.word(0));
            if c.word(1) == 0 {
                e.register(0x00aa_13e0, |_, _| ret(0));
            }
            vec![this, e.mem.alloc(16)]
        })
        .run()
        .assert_same();
}

#[test]
fn textures_present() {
    Diff::new(entry!(0x00bb_3400,tree::check_branch_textures(Ptr, u32, u32, u32) -> u32))
        .with_textures_present()
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_3440, tree::check_texture(Ptr, u32, u32, u32)))
        .with_textures_present()
        .run()
        .assert_same();
}

#[test]
fn rtti_and_callback() {
    Diff::new(entry!(0x00bb_3880, tree::visit_texture(Ptr, u32, u32)))
        .tree()
        .inputs(&[
            Input::Flag,
            Input::Of(&[0, 0x011f_444c, 0x011f_4ac4]),
            Input::Flag,
        ])
        .setup(|e, c| {
            let this = property(e, c.word(0));
            let parent = c.word(1);
            let record = e.mem.alloc(8);
            set(e, record + 4, parent);
            e.map(0x011f_4000, 0x1000);
            set(e, 0x011f_444c + 4, 0);
            set(e, 0x011f_4ac4 + 4, 0);
            let clear = c.word(2) != 0;
            e.register_double(VT_FN + 8, move |e, _| {
                if clear {
                    set(e, this + 0x7c, 0);
                }
                ret(record)
            });
            e.register(VT_FN + 0x200, |_, _| ret(0));
            vec![this, VT_FN + 0x200, 0x1234]
        })
        .run()
        .assert_same();
}

#[test]
fn vertex_streams() {
    Diff::new(entry!(0x00bb_3280,tree::branch_stream(Ptr, u32) -> u32))
        .with_vertex_streams()
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_3fc0,tree::leaf_stream(Ptr, u32) -> u32))
        .with_vertex_streams()
        .run()
        .assert_same();
}

#[test]
fn leaf_light_selection() {
    Diff::new(entry!(0x00bb_3a50,tree::leaf_passes(Ptr, u32, u32, u32, u32, u32, u32) -> u32))
        .common()
        .family(&engine_typed::scene::SCENE)
        .goes_by_address(&[0x00b4_f5c0, 0x00b7_07d0, 0x00b7_0600])
        .inputs(&[
            Input::Flag,
            Input::Of(&[3, 4]),
            Input::Flag,
            Input::Of(&[2, 9]),
        ])
        .setup(|e, c| {
            let this = passes_2x::property(e);
            let acc = e.mem.alloc(0x198);
            let object = e.mem.alloc(0xe4);
            set(e, acc + 0x194, object);
            set(e, object + 0xe0, 0x3060);
            let lights = c.word(0);
            e.register_double(0x00b4_f5c0, move |_, _| ret(acc));
            e.register_double(0x00b7_07d0, move |_, _| ret(lights));
            e.register(0x00b7_0600, |_, _| ret(0x3210));
            set(e, this + 0x38, c.word(1));
            e.mem.set_u8(this + 0x74, c.word(2) as u8);
            let count = e.mem.alloc(4);
            set(e, count, 0x7777_8888);
            vec![this, 0x4321, 3, count, c.word(3), 5, 6]
        })
        .run()
        .assert_same();
}
