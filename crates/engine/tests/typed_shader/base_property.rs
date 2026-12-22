//! Shader-property flags, the stream's four fields, and controller ownership.
use super::{ret, set, vtable, Common, ROUNDING_BY_THREAD, VT_FN};
use engine_core::{
    prelude::*,
    typed::diff::{Diff, Input},
};
use engine_typed::shader::base_property as base;

const BASE: &[u32] = &[
    0x00a5_c200,
    0x00a5_c240,
    0x00a5_c6a0,
    0x00a5_d7a0,
    0x00aa_13e0,
    0x00aa_1460,
    0x00a9_5190,
    0x00a8_15c0,
];
fn property(e: &mut Engine) -> u32 {
    let p = e.mem.alloc(0x60);
    e.mem.write(p, &[0x6b; 0x60]);
    for (at, value) in [
        (0x20, 0x4221),
        (0x24, 0x1221),
        (0x28, 0x7f80_0001),
        (0x2c, 0x8000_0000),
        (0x58, 0x1234_5678),
        (0x5c, 0x3e4c_cccd),
    ] {
        set(e, p + at, value);
    }
    p
}
fn controller(e: &mut Engine, refs: u32) -> u32 {
    let p = e.mem.alloc(8);
    let vt = vtable(e, &[]);
    set(e, p, vt);
    set(e, p + 4, refs);
    p
}
pub(super) fn stream(e: &mut Engine, flags: u32) -> Vec<u32> {
    let p = property(e);
    let stream = e.mem.alloc(0x254);
    let reader = e.mem.alloc(16);
    let writer = e.mem.alloc(32);
    set(e, stream + 0x24c, reader);
    set(e, stream + 0x250, writer);
    set(e, reader + 8, VT_FN + 8);
    set(e, writer + 12, VT_FN + 12);
    e.register_double(VT_FN + 8, move |e, a| {
        assert_eq!(e.mem.u32(a[3]), 4);
        let i = e.mem.u32(a[0] + 4) / 4;
        set(e, a[1], [0x6903, 0x4900, flags, 0x3f00_0021][i as usize]);
        ret(4)
    });
    e.register(VT_FN + 12, |e, a| {
        assert_eq!(e.mem.u32(a[3]), 4);
        let offset = e.mem.u32(a[0] + 4);
        let v = e.mem.u32(a[1]);
        set(e, a[0] + 16 + offset, v);
        ret(4)
    });
    e.register(0x00a9_5190, |_, _| Ret::default());
    e.register(0x00a8_15c0, |_, _| Ret::default());
    vec![p, stream]
}
trait PropertyCase {
    fn shader_base(self) -> Self;
    fn copying(self) -> Self;
}
impl PropertyCase for Diff {
    fn shader_base(self) -> Self {
        self.common()
            .control_words(ROUNDING_BY_THREAD)
            .goes_by_address(BASE)
    }
    fn copying(self) -> Self {
        self.shader_base().inputs(&[Input::Flag]).setup(|e, c| {
            super::sky_property::stand_ins(e);
            let p = property(e);
            let dest = if c.word(0) == 0 { e.mem.alloc(0x60) } else { p };
            vec![p, dest, 0x3210]
        })
    }
}

#[test]
fn copy_shade() {
    Diff::new(entry!(0x00a8_1430, base::copy_shade(Ptr, u32, u32)))
        .copying()
        .run()
        .assert_same();
}

#[test]
fn delete_shade() {
    Diff::new(entry!(0x00a8_1460, base::delete_shade(Ptr,u32)->Ptr))
        .shader_base()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            super::sky_property::stand_ins(e);
            vec![property(e), c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn copy_members() {
    Diff::new(entry!(0x00ba_8b10, base::copy_members(Ptr, u32, u32)))
        .copying()
        .run()
        .assert_same();
}

#[test]
fn set_player_mode() {
    Diff::new(entry!(0x00ba_8b60, base::set_player_mode(u32)))
        .shader_base()
        .inputs(&[Input::Of(&[0, 1, 255, 256])])
        .setup(|e, c| {
            e.map(0x0120_0000, 0x1000);
            e.mem.set_u8(0x0120_045c, 0x81);
            vec![c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn toggle_console() {
    Diff::new(entry!(0x00ba_8b70, base::toggle_console()->u8))
        .shader_base()
        .inputs(&[Input::Of(&[0, 1, 0x80])])
        .setup(|e, c| {
            e.map(0x0120_0000, 0x1000);
            e.mem.set_u8(0x0120_045d, c.word(0) as u8);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn post_link() {
    Diff::new(entry!(0x00ba_8be0, base::post_link(Ptr, u32)))
        .shader_base()
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            super::sky_property::stand_ins(e);
            let p = property(e);
            set(e, p + 0x20, c.word(0) << 26);
            vec![p, 0xab00]
        })
        .run()
        .assert_same();
}

#[test]
fn motion_blur() {
    Diff::new(entry!(0x00ba_8d00, base::motion_blur(Ptr, u8)))
        .shader_base()
        .inputs(&[Input::Flag, Input::Of(&[0, 1, 0x100, 0x102])])
        .setup(|e, c| {
            let p = property(e);
            set(e, p + 0x20, 0x80 | (c.word(0) << 4));
            vec![p, c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn construct() {
    Diff::new(entry!(0x00ba_8e50, base::construct(Ptr)->Ptr))
        .shader_base()
        .setup(|e, _| {
            super::sky_property::stand_ins(e);
            vec![property(e)]
        })
        .run()
        .assert_same();
}

#[test]
fn copy_to() {
    Diff::new(entry!(0x00ba_8f60, base::copy_to(Ptr, u32)))
        .shader_base()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            super::sky_property::stand_ins(e);
            let src = property(e);
            let dest = e.mem.alloc(0x60);
            let controller_ptr = if c.word(0) == 0 { 0 } else { controller(e, 3) };
            let old = match c.word(0) {
                0 | 1 => 0,
                2 => controller_ptr,
                3 => controller(e, 1),
                _ => controller(e, 2),
            };
            set(e, src + 12, controller_ptr);
            set(e, dest + 12, old);
            e.register(VT_FN + 0x98, |e, a| {
                set(e, a[1] + 0x34, a[0]);
                Ret::default()
            });
            vec![src, dest]
        })
        .run()
        .assert_same();
}

#[test]
fn create_clone() {
    Diff::new(entry!(0x00ba_8ff0, base::create_clone(Ptr,u32)->u32))
        .shader_base()
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            super::sky_property::stand_ins(e);
            e.map(0, 0x1000);
            if c.word(0) == 0 {
                e.register(0x00aa_13e0, |_, _| ret(0));
            }
            vec![property(e), 0xfe01]
        })
        .run()
        .assert_same();
}

#[test]
fn create() {
    Diff::new(entry!(0x00ba_9250, base::create()->u32))
        .shader_base()
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            super::sky_property::stand_ins(e);
            if c.word(0) == 0 {
                e.register(0x00aa_13e0, |_, _| ret(0));
            }
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn load() {
    Diff::new(entry!(0x00ba_92c0, base::load(Ptr, u32)))
        .shader_base()
        .inputs(&[Input::Of(&[0x12, 0x2012, 0xa012])])
        .setup(|e, c| stream(e, c.word(0)))
        .run()
        .assert_same();
}

#[test]
fn save() {
    Diff::new(entry!(0x00ba_9380, base::save(Ptr, u32)))
        .shader_base()
        .setup(|e, _| stream(e, 0))
        .run()
        .assert_same();
}

#[test]
fn capture_transforms() {
    Diff::new(entry!(0x00ba_9420, base::capture_transforms(Ptr)))
        .shader_base()
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, c| {
            for page in [0x0120_0000, 0x011f_9000, 0x011a_d000] {
                e.map(page, 0x1000);
            }
            let source = e.mem.alloc(0xa00);
            let object = e.mem.alloc(0x90);
            set(e, 0x011f_9508, source);
            for i in 0..32 {
                set(e, source + 0x980 + i * 4, 0x2100 + i);
            }
            for (offset, bits) in [
                (0x68, 0xff80_0055),
                (0x74, 0x3e77_7788),
                (0x80, 0x8000_0000),
            ] {
                set(e, object + offset, bits);
            }
            e.mem.set_u8(0x0120_045c, c.word(0) as u8);
            e.mem.set_u8(0x0120_045d, c.word(1) as u8);
            e.mem.set_u8(0x011a_dcdc, 1);
            vec![object]
        })
        .run()
        .assert_same();
}

fn branch(e: &mut Engine, kind: u32) -> u32 {
    let p = e.mem.alloc(0xb0);
    let vt = vtable(e, &[]);
    set(e, p, vt);
    set(e, p + 0x30, kind);
    p
}
fn tree(e: &mut Engine, mode: u32) -> u32 {
    for slot in [0x18, 0x1c] {
        e.register(VT_FN + slot, |e, a| {
            ret(u32::from(e.mem.u32(a[0] + 0x30) == 1))
        });
    }
    e.register(VT_FN + 12, |e, a| {
        ret(if e.mem.u32(a[0] + 0x30) == 2 { a[0] } else { 0 })
    });
    e.register(VT_FN + 0x8c, |_, _| ret(3));
    if mode == 0 {
        return 0;
    }
    let root = branch(e, 2);
    if mode == 1 {
        return root;
    }
    let children = e.mem.alloc(20);
    set(e, root + 0xa0, children);
    e.mem.set_u16(root + 0xa6, 5);
    for (i, kind) in [(0, 1), (2, 0), (3, 1), (4, 1)] {
        let child = branch(e, kind);
        set(e, children + 4 * i, child);
        if i < 3 {
            continue;
        }
        let list = e.mem.alloc(12);
        let property = property(e);
        let vt = vtable(e, &[]);
        set(e, property, vt);
        set(e, property + 0x20, if i == 3 { 0x10 } else { 0 });
        set(e, property + 0x24, if i == 3 { 0x20 } else { 0 });
        set(e, child + 0x24, list);
        set(e, list + 8, property);
    }
    root
}
#[test]
fn toggle_motion() {
    Diff::new(entry!(0x00ba_90a0, base::toggle_motion(u32)))
        .common()
        .family(&engine_typed::cell_refs::CELL_REFS)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| vec![tree(e, c.word(0))])
        .run()
        .assert_same();
}
#[test]
fn set_motion() {
    Diff::new(entry!(0x00ba_9120, base::set_motion(u32, u32)))
        .common()
        .family(&engine_typed::cell_refs::CELL_REFS)
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 0x100])])
        .setup(|e, c| vec![tree(e, c.word(0)), c.word(1)])
        .run()
        .assert_same();
}
#[test]
fn set_tree_flag() {
    Diff::new(entry!(0x00ba_91a0, base::set_tree_flag(u32, u32, u32)))
        .common()
        .family(&engine_typed::cell_refs::CELL_REFS)
        .inputs(&[
            Input::Of(&[0, 1, 2]),
            Input::Of(&[4, 37]),
            Input::Of(&[0, 1, 0x100]),
        ])
        .setup(|e, c| vec![tree(e, c.word(0)), c.word(1), c.word(2)])
        .run()
        .assert_same();
}

pub(super) const VIEWER: &[u32] = &[
    0x00a8_1600,
    0x00a7_d330,
    0x00a7_d370,
    0x00a7_d4d0,
    0x00a7_d510,
    0x00a7_d550,
    0x00a7_d5e0,
];
pub(super) fn labels(e: &mut Engine) {
    e.map(0x0120_0000, 0x1000);
    set(e, 0x0120_0464, 0x1234);
    e.register(0x00a8_1600, |_, _| Ret::default());
    for &addr in &VIEWER[1..] {
        e.register(addr, |_, a| ret(a[0]));
    }
    e.register(0x00b4_f9d0, |_, a| ret(0x9900 + a[0]));
}
#[test]
fn viewer_strings() {
    Diff::new(entry!(0x00ba_9890, base::viewer_strings(Ptr, u32)))
        .with_shader_doubles()
        .family(&engine_typed::process::PROCESS)
        .goes_by_address(VIEWER)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[
            Input::Of(&[0, 1, 2]),
            Input::Flag,
            Input::Of(&[0, 0x3f80_0000, 0x7f80_0021, 0xbf80_0000]),
        ])
        .setup(|e, c| {
            labels(e);
            let p = property(e);
            let flags = if c.word(1) == 0 { 0 } else { u32::MAX };
            set(e, p + 0x20, flags);
            set(e, p + 0x24, flags);
            set(e, p + 0x28, c.word(2));
            set(e, p + 0x2c, c.word(2));
            set(e, p + 0x5c, c.word(2));
            set(e, p + 0x30, 0x7f80_0042);
            let strings = super::pass_list::empty(e, 80);
            e.mem.set_u16(strings + 8, 1);
            e.register(0x0096_ad30, |e, a| {
                assert!(a[1] <= 80);
                e.mem.set_u16(a[0] + 8, a[1] as u16);
                Ret::default()
            });
            let list = if c.word(0) == 0 {
                0
            } else {
                super::pass_list::empty(e, 3)
            };
            set(e, p + 0x3c, list);
            if c.word(0) == 2 {
                for kind in [0x2f6, 0x2f7, 0x271] {
                    let item = super::passes_2x::append(e, list, kind, 0);
                    e.mem.set_u8(item + 7, u8::from(kind == 0x271));
                }
            }
            vec![p, strings]
        })
        .goes_by_address(&[0x0096_ad30])
        .run()
        .assert_same();
}
