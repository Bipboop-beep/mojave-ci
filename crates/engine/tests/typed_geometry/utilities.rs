use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::geometry::{utilities, GEOMETRY};

fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&GEOMETRY)
        .family_with_doubles(&engine_typed::animation::ANIMATION)
        .family_with_doubles(&engine_typed::cell_refs::CELL_REFS)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::culling::CULLING)
        .family_with_doubles(&engine_typed::dispatch::DISPATCH)
        .family_with_doubles(&engine_typed::forms::FORMS)
        .family_with_doubles(&engine_typed::game_update::GAME_UPDATE)
        .family_with_doubles(&engine_typed::pathing::PATHING)
        .family_with_doubles(&engine_typed::scene::SCENE)
        .family(&leaf::LEAVES)
}

fn ret(value: u32) -> Ret {
    value.into_ret()
}
fn tree(e: &mut Engine, mode: u32) -> u32 {
    let root = e.mem.alloc(0xb0);
    let child = e.mem.alloc(0xb0);
    let children = e.mem.alloc(8);
    let table = e.mem.alloc(0xa0);
    for (off, target) in [
        (8, 0xf10001),
        (12, 0xf10002),
        (0x1c, 0xf10003),
        (0x30, 0xf10004),
        (0x8c, 0xf10005),
        (0x9c, 0xf10006),
    ] {
        e.mem.set_u32(table + off, target);
    }
    for obj in [root, child] {
        e.mem.set_u32(obj, table);
        e.mem.set_u32(obj + 0x30, 0x1111);
    }
    e.mem.set_u32(root + 0xa0, children);
    e.mem.set_u16(root + 0xa6, 2);
    e.mem.set_u32(children + 4, child);
    let base = e.mem.alloc(8);
    e.mem.set_u32(base + 4, NI_NODE_RTTI);
    e.register_double(0xf10001, move |_, a| {
        ret(if a[0] == root {
            base
        } else {
            NI_SOURCE_TEXTURE_RTTI
        })
    });
    e.map(NI_SOURCE_TEXTURE_RTTI, 8);
    e.map(NI_NODE_RTTI, 8);
    e.register_double(0xf10002, move |_, a| {
        ret(if a[0] == root { root } else { 0 })
    });
    e.register_double(0xf10003, move |_, _| ret(u32::from(mode == 2)));
    e.register_double(0xf10004, move |_, _| ret(u32::from(mode == 3)));
    e.register_double(0xf10005, move |_, _| {
        ret(if mode == 1 { 0xabcd } else { 0 })
    });
    e.register(0xf10006, |_, _| ret(0xcafe));
    let controller = e.mem.alloc(0x80);
    e.mem.set_u32(controller + 0x78, child);
    e.mem.set_u16(controller + 0x42, 2);
    let property = e.mem.alloc(0x40);
    let vt = e.mem.alloc(12);
    e.mem.set_u32(property, vt);
    e.mem.set_u32(vt + 8, 0xf10007);
    e.register(0xf10007, |_, _| ret(NI_TEXTURING_PROPERTY_RTTI));
    e.register_double(GET_CONTROLLER, move |_, a| {
        ret(if mode == 1 || mode == 4 || a[0] == property {
            controller
        } else {
            0
        })
    });
    e.register_double(GET_PROPERTY, move |_, _| {
        ret(if mode == 2 { property } else { 0 })
    });
    e.register(FLIP_CONTROLLER_GET_TEXTURE, |_, a| ret(a[1] * 0x44));
    for addr in [
        OBJECT_FLAG_CALL,
        TEXTURE_VISIT,
        INTERLOCKED_DECREMENT,
        FIXED_STRING_ASSIGN,
        STRCPY_S,
        STRCAT_S,
        NI_FILENAME_CONSTRUCT,
    ] {
        e.register(addr, |_, _| Ret::default());
    }
    e.map(FIXED_STRING_NONE, 4);
    e.register_double(FIXED_STRING_CREATE, move |_, _| {
        ret(if mode == 3 { 0 } else { 0x448 })
    });
    e.register_double(STRSTR, move |_, _| ret(if mode == 2 { 0 } else { 0x224 }));
    if mode != 0 {
        e.mem.set_u32(root + 8, 0x880);
    }
    root
}

#[test]
fn subtree() {
    Diff::new(entry!(0x00c4_b220, utilities::mark_tree(Ptr)))
        .with(check)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            let root = tree(e, c.word(0));
            vec![if c.word(0) == 0 { 0 } else { root }]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00c4_b500,
        utilities::selective_update(Ptr<engine_typed::culling::layout::NiAVObject>)
    ))
    .with(check)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let root = tree(e, c.word(0));
        vec![if c.word(0) == 0 { 0 } else { root }]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00c4_bd80, utilities::visit_textures(Ptr, u32)))
        .with(check)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            let root = tree(e, c.word(0));
            vec![if c.word(0) == 0 { 0 } else { root }, 0x448]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c4_bb40, utilities::texture_name(Ptr) -> u32))
        .with(check)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            let root = tree(e, 0);
            let child = e.mem.u32(e.mem.u32(root + 0xa0) + 4);
            e.mem.set_u32(child + 0x34, 0x88);
            vec![[0, root, child][usize::try_from(c.word(0)).unwrap()]]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c4_bbc0, utilities::rename(Ptr, u32)))
        .with(check)
        .inputs(&[Input::Of(&[0, 1, 3])])
        .setup(|e, c| {
            let root = tree(e, c.word(0));
            vec![root, 0x684]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c4_bd20, utilities::find_separator(Ptr) -> u32))
        .with(check)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| vec![tree(e, c.word(0))])
        .run()
        .assert_same();
}

#[test]
fn lookup() {
    Diff::new(entry!(0x00c4_b310, utilities::lookup_text(Ptr, Ptr, bool) -> u32))
        .with(check)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
        ])
        .setup(|e, c| {
            let root = tree(e, c.word(0));
            let slot = e.mem.alloc(4);
            e.mem.set_u32(slot, c.word(1));
            vec![
                if c.word(0) == 0 { 0 } else { root },
                if c.word(1) == 0 { 0 } else { slot },
                c.word(2),
            ]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c4_b470, utilities::lookup_handle(Ptr, Ptr, bool) -> Ptr))
        .with(check)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
        ])
        .setup(|e, c| {
            let root = tree(e, c.word(0));
            let slot = e.mem.alloc(4);
            e.mem.set_u32(slot, c.word(1));
            vec![if c.word(0) == 0 { 0 } else { root }, slot, c.word(2)]
        })
        .run()
        .assert_same();
}

fn vectors(e: &mut Engine) {
    e.register(POINT_UNITIZE, |e, a| {
        let p = a[0];
        let (x, y, z) = (e.mem.f32(p), e.mem.f32(p + 4), e.mem.f32(p + 8));
        let length = (x * x + y * y + z * z).sqrt();
        if length > 0.0 {
            e.mem.set_f32(p, x / length);
            e.mem.set_f32(p + 4, y / length);
            e.mem.set_f32(p + 8, z / length);
        }
        Ret::default()
    });
    e.register(POINT_CROSS, |e, a| {
        let (p, out, q) = (a[0], a[1], a[2]);
        let (ax, ay, az) = (e.mem.f32(p), e.mem.f32(p + 4), e.mem.f32(p + 8));
        let (bx, by, bz) = (e.mem.f32(q), e.mem.f32(q + 4), e.mem.f32(q + 8));
        e.mem.set_f32(out, ay * bz - az * by);
        e.mem.set_f32(out + 4, az * bx - ax * bz);
        e.mem.set_f32(out + 8, ax * by - ay * bx);
        ret(out)
    });
    e.register(FABS, |_, a| f64::take(a, &mut 0).abs().into_ret());
}

#[test]
fn axes() {
    Diff::new(entry!(0x00c4_b600, utilities::rotation(Ptr, f32, f32, f32) -> Ptr))
        .with(check)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            vectors(e);
            let [x, y, z] = [
                [1f32, 2., 3.],
                [2., 1., 3.],
                [3., 2., 1.],
                [0., 0., 0.],
                [1., 1., -1.],
            ][usize::try_from(c.word(0)).unwrap()];
            vec![e.mem.alloc(36), x.to_bits(), y.to_bits(), z.to_bits()]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c4_b8a0, utilities::rotation_transposed(Ptr, f32, f32, f32) -> Ptr))
        .with(check)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            vectors(e);
            let [x, y, z] = [
                [1f32, 2., 3.],
                [2., 1., 3.],
                [3., 2., 1.],
                [0., 0., 0.],
                [1., 1., -1.],
            ][usize::try_from(c.word(0)).unwrap()];
            vec![e.mem.alloc(36), x.to_bits(), y.to_bits(), z.to_bits()]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00c4_bf40,
        utilities::reflect_camera(Ptr, Ptr, Ptr)
    ))
    .with(check)
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, c| {
        e.map(0x0101_1000, 0x1000);
        e.set_global(TWO, 2.0f64);
        // Column i of the source rotation is (i+1, 0, 0) etc.: a test pattern.
        e.register(MATRIX_GET_COLUMN, |e, a| {
            for k in 0..3 {
                let v = e.mem.f32(a[0] + 12 * k + 4 * a[1]);
                e.mem.set_f32(a[2] + 4 * k, v);
            }
            Ret::default()
        });

        e.register(POINT_SCALE, |e, a| {
            let s = f32::from_bits(a[2]);
            for k in 0..3 {
                let v = e.mem.f32(a[0] + 4 * k) * s;
                e.mem.set_f32(a[1] + 4 * k, v);
            }
            ret(a[1])
        });
        e.register(POINT_ADD, |e, a| {
            for k in 0..3 {
                let v = e.mem.f32(a[0] + 4 * k) + e.mem.f32(a[2] + 4 * k);
                e.mem.set_f32(a[1] + 4 * k, v);
            }
            ret(a[1])
        });
        e.register(SCALE_POINT, |e, a| {
            let s = f32::from_bits(a[1]);
            for k in 0..3 {
                let v = e.mem.f32(a[2] + 4 * k) * s;
                e.mem.set_f32(a[0] + 4 * k, v);
            }
            ret(a[0])
        });
        e.register(POINT_SUBTRACT, |e, a| {
            for k in 0..3 {
                let v = e.mem.f32(a[0] + 4 * k) - e.mem.f32(a[2] + 4 * k);
                e.mem.set_f32(a[1] + 4 * k, v);
            }
            ret(a[1])
        });
        e.register(MATRIX_SET_COLUMNS, |e, a| {
            for c in 0..3 {
                for k in 0..3 {
                    let v = e.mem.f32(a[1 + usize::try_from(c).unwrap()] + 4 * k);
                    e.mem.set_f32(a[0] + 12 * k + 4 * c, v);
                }
            }
            Ret::default()
        });
        e.register(POINT_UNITIZE, |_, _| Ret::default());
        e.register(FABS, |_, a| f64::take(a, &mut 0).abs().into_ret());
        e.register(CAMERA_SET_VIEW_FRUSTUM, |_, _| Ret::default());
        e.register(RECORD_INIT, |e, a| {
            for k in 0..3 {
                e.mem
                    .set_u32(a[0] + 4 * u32::try_from(k).unwrap(), a[1 + k]);
            }
            Ret::default()
        });
        e.register(AV_OBJECT_UPDATE_WITH, |_, _| Ret::default());

        let source = e.mem.alloc(0x100);
        let target = e.mem.alloc(0x100);
        let plane = e.mem.alloc(0x10);
        if c.word(1) == 0 {
            e.mem.set_f32(plane + 8, 1.0);
        } else {
            e.mem.set_f32(plane, 0.6);
            e.mem.set_f32(plane + 4, -0.8);
        }
        e.mem.set_f32(plane + 0x0c, 1.0);
        e.mem.set_f32(source + 0x8c, 2.0);
        e.mem.set_f32(source + 0x90, 3.0);
        e.mem.set_f32(source + 0x94, 5.0);
        // Identity rotation.
        for k in 0..3 {
            e.mem.set_f32(source + 0x68 + 16 * k, 1.0);
        }
        e.mem.set_f32(source + 0x98, -1.5);
        vec![source, plane, if c.word(0) == 0 { target } else { source }]
    })
    .run()
    .assert_same();
}

const AV_OBJECT_UPDATE_WITH: u32 = 0x00a5_9c60;
const CAMERA_SET_VIEW_FRUSTUM: u32 = 0x00a6_faf0;
const FABS: u32 = 0x00ec_6cde;
const FIXED_STRING_ASSIGN: u32 = 0x0043_ba10;
const FIXED_STRING_CREATE: u32 = 0x00a5_b690;
const FIXED_STRING_NONE: u32 = 0x0109_b220;
const FLIP_CONTROLLER_GET_TEXTURE: u32 = 0x00a4_f300;
const GET_CONTROLLER: u32 = 0x00a5_c570;
const GET_PROPERTY: u32 = 0x00a5_9d30;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const MATRIX_GET_COLUMN: u32 = 0x0043_9f50;
const MATRIX_SET_COLUMNS: u32 = 0x0047_6980;
const NI_FILENAME_CONSTRUCT: u32 = 0x00aa_27d0;
const NI_NODE_RTTI: u32 = 0x011f_4428;
const NI_SOURCE_TEXTURE_RTTI: u32 = 0x011f_444c;
const NI_TEXTURING_PROPERTY_RTTI: u32 = 0x011f_49a4;
const OBJECT_FLAG_CALL: u32 = 0x0054_6780;
const POINT_ADD: u32 = 0x0043_9e90;
const POINT_CROSS: u32 = 0x004b_3800;
const POINT_SCALE: u32 = 0x0045_bb20;
const POINT_SUBTRACT: u32 = 0x0043_9ef0;
const POINT_UNITIZE: u32 = 0x004a_0c10;
const RECORD_INIT: u32 = 0x0043_d410;
const SCALE_POINT: u32 = 0x004a_3760;
const STRCAT_S: u32 = 0x00ec_6bd2;
const STRCPY_S: u32 = 0x00ec_65a6;
const STRSTR: u32 = 0x00ec_7750;
const TEXTURE_VISIT: u32 = 0x00c4_c8d0;
const TWO: u32 = 0x0101_1590;
