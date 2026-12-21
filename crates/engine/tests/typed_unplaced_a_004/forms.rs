//! Differential tests for the 39 form functions in `engine_typed::forms::unplaced_a_004`.

use super::chunks;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::forms::{unplaced_a_004 as u4, FORMS};
use engine_typed::{ai, cell_refs, crt, dispatch, draw_f, extra_data, magic, pathing, scene, sky};

use super::{map_page, patterned, ROUNDING_BY_THREAD};

const TES_DATA_HANDLER: u32 = 0x011c_3f2c;
const REGION_DEFAULT_F28: u32 = 0x0101_2054;
const FLOAT_MAX_ADDR: u32 = 0x0101_6970;
const FLOAT_MIN_ADDR: u32 = 0x0101_5f5c;
const DOUBLE_FLOAT_MAX_ADDR: u32 = 0x0102_31b0;
const DOUBLE_FLOAT_MIN_ADDR: u32 = 0x0102_41b0;
const DOUBLE_ONE_ADDR: u32 = 0x0101_2070;
const DOUBLE_TWO_ADDR: u32 = 0x0101_1590;
const DOUBLE_ZERO_ADDR: u32 = 0x0101_2060;
const NEAR_EQUAL_TOLERANCE: u32 = 0x0101_7d00;

const OPERATOR_NEW: u32 = 0x0040_1000;
const OPERATOR_DELETE: u32 = 0x0040_1030;
const SET_FORM_TYPE: u32 = 0x004f_15a0;
const LIST_COUNT_5AE380: u32 = 0x005a_e380;
const LIST_APPEND_5AE3D0: u32 = 0x005a_e3d0;
const POLYGON_COUNT_59BB30: u32 = 0x0059_bb30;
const LOAD_MODEL_CHUNK: u32 = 0x0048_92d0;
const UNPACK_TEXTURE_SWAP: u32 = 0x0048_a7b0;
const LOAD_TEXTURE_CHUNK: u32 = 0x0048_e3d0;
const FLAGS: &[u32] = &[0, 1, 2, u32::MAX];

fn install_alloc_doubles(e: &mut Engine, fail_on: u32) {
    let counter = e.mem.alloc(4);
    e.mem.set_u32(counter, 0);
    e.register_double(OPERATOR_NEW, move |e, a| {
        let call_idx = e.mem.u32(counter).wrapping_add(1);
        e.mem.set_u32(counter, call_idx);
        if fail_on != 0 && call_idx == fail_on {
            return 0u32.into_ret();
        }
        patterned(e, a[0]).into_ret()
    });
    e.register_double(OPERATOR_DELETE, |e, a| {
        if a[0] != 0 {
            e.mem.set_u32(a[0], 0xdead_f00d);
        }
        Ret::default()
    });
}

fn install_polygon_globals(e: &mut Engine) {
    for addr in [
        FLOAT_MAX_ADDR,
        FLOAT_MIN_ADDR,
        DOUBLE_FLOAT_MAX_ADDR,
        DOUBLE_FLOAT_MIN_ADDR,
        DOUBLE_ONE_ADDR,
        DOUBLE_TWO_ADDR,
        DOUBLE_ZERO_ADDR,
        NEAR_EQUAL_TOLERANCE,
    ] {
        map_page(e, addr);
    }
    e.set_global::<f32>(FLOAT_MAX_ADDR, f32::MAX);
    e.set_global::<f32>(FLOAT_MIN_ADDR, -f32::MAX);
    e.set_global::<f64>(DOUBLE_FLOAT_MAX_ADDR, f64::from(f32::MAX));
    e.set_global::<f64>(DOUBLE_FLOAT_MIN_ADDR, f64::from(-f32::MAX));
    e.set_global::<f64>(DOUBLE_ONE_ADDR, 1.0);
    e.set_global::<f64>(DOUBLE_TWO_ADDR, 2.0);
    e.set_global::<f64>(DOUBLE_ZERO_ADDR, 0.0);
    e.set_global::<f32>(NEAR_EQUAL_TOLERANCE, 0.001);
}

fn install_list_helpers(e: &mut Engine) {
    e.register(LIST_APPEND_5AE3D0, |e, a| {
        let list = a[0];
        let item = e.mem.u32(a[1]);
        if e.mem.u32(list) == 0 && e.mem.u32(list + 4) == 0 {
            e.mem.set_u32(list, item);
        } else {
            let old_item = e.mem.u32(list);
            let old_next = e.mem.u32(list + 4);
            let node = patterned(e, 8);
            e.mem.set_u32(node, old_item);
            e.mem.set_u32(node + 4, old_next);
            e.mem.set_u32(list, item);
            e.mem.set_u32(list + 4, node);
        }
        Ret::default()
    });
    e.register(POLYGON_COUNT_59BB30, |e, a| {
        let mut node = a[0];
        let mut count = 0u32;
        while node != 0 && e.mem.u32(node) != 0 {
            count += 1;
            node = e.mem.u32(node + 4);
        }
        count.into_ret()
    });
}

fn make_point(e: &mut Engine, x: f32, y: f32) -> u32 {
    let pt = patterned(e, 8);
    e.mem.set_f32(pt, x);
    e.mem.set_f32(pt + 4, y);
    pt
}

fn make_polygon(e: &mut Engine, pts: &[(f32, f32)], owns: u8) -> u32 {
    let list = patterned(e, 0x28);
    e.mem.set_u32(list, 0);
    e.mem.set_u32(list + 4, 0);
    e.mem.set_u32(list + 8, 0);
    e.mem.set_u8(list + 0xc, owns);
    e.mem.set_f32(list + 0x10, f32::MAX);
    e.mem.set_f32(list + 0x14, f32::MAX);
    e.mem.set_f32(list + 0x18, -f32::MAX);
    e.mem.set_f32(list + 0x1c, -f32::MAX);
    e.mem.set_u32(list + 0x24, pts.len() as u32);
    let mut prev = 0u32;
    for (i, &(x, y)) in pts.iter().enumerate() {
        let pt = make_point(e, x, y);
        if i == 0 {
            e.mem.set_u32(list, pt);
            prev = list;
        } else {
            let node = patterned(e, 8);
            e.mem.set_u32(node, pt);
            e.mem.set_u32(node + 4, 0);
            e.mem.set_u32(prev + 4, node);
            prev = node;
        }
    }
    list
}

fn make_list(e: &mut Engine, items: &[u32]) -> u32 {
    let head = patterned(e, 8);
    e.mem.set_u32(head, 0);
    e.mem.set_u32(head + 4, 0);
    let mut prev = head;
    for (i, &item) in items.iter().enumerate() {
        if i == 0 {
            e.mem.set_u32(head, item);
        } else {
            let node = patterned(e, 8);
            e.mem.set_u32(node, item);
            e.mem.set_u32(node + 4, 0);
            e.mem.set_u32(prev + 4, node);
            prev = node;
        }
    }
    head
}

#[test]
fn region_construct() {
    const INIT_FLOATS: &[u32] = &[(-1.0f32).to_bits(), (-1.375f32).to_bits(), 0x7f80_0001];
    Diff::new(entry!(0x004f_0770, u4::region_construct(Ptr) -> Ptr))
        .family_with_doubles(&FORMS)
        .family_with_doubles(&crt::CRT)
        .family(&ai::AI)
        .family(&leaf::LEAVES)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(INIT_FLOATS)])
        .setup(|e, case| {
            map_page(e, REGION_DEFAULT_F28);
            e.set_global::<u32>(REGION_DEFAULT_F28, case.word(1));
            install_alloc_doubles(e, case.word(0));
            e.register_double(0x0048_3370, |e, a| {
                e.mem.set_u32(a[0], 0x0102_0001);
                a[0].into_ret()
            });
            e.register(SET_FORM_TYPE, |e, a| {
                e.mem.set_u8(a[0] + 4, a[1] as u8);
                Ret::default()
            });
            vec![patterned(e, 0x38)]
        })
        .run()
        .assert_same();
}

#[test]
fn region_deleting_destructor() {
    Diff::new(entry!(0x004f_0890, u4::region_deleting_destructor(Ptr, u32) -> Ptr))
        .family_with_doubles(&FORMS)
        .family_with_doubles(&draw_f::DRAW_F)
        .family(&sky::SKY)
        .family(&scene::SCENE)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(FLAGS), Input::Flag])
        .setup(|e, case| {
            install_alloc_doubles(e, 0);
            e.register_double(0x0048_3630, |e, a| {
                e.mem.set_u32(a[0], 0x0102_ffff);
                Ret::default()
            });
            e.register_double(0x004f_3360, |e, a| {
                e.mem.set_u32(a[0], 0x0102_3360);
                Ret::default()
            });
            e.register_double(0x004f_7740, |e, a| {
                e.mem.set_u32(a[0], 0x0102_7740);
                Ret::default()
            });
            let region = patterned(e, 0x38);
            if case.word(1) != 0 {
                let data_list = patterned(e, 0xc);
                let p1 = patterned(e, 0x28);
                let points = make_list(e, &[p1]);
                e.mem.set_u32(region + 0x18, data_list);
                e.mem.set_u32(region + 0x1c, points);
            } else {
                e.mem.set_u32(region + 0x18, 0);
                e.mem.set_u32(region + 0x1c, 0);
            }
            vec![region, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn region_destruct() {
    Diff::new(entry!(0x004f_08c0, u4::region_destruct(Ptr)))
        .family_with_doubles(&FORMS)
        .family_with_doubles(&draw_f::DRAW_F)
        .family(&sky::SKY)
        .family(&scene::SCENE)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Flag, Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            install_alloc_doubles(e, 0);
            e.register_double(0x0048_3630, |e, a| {
                e.mem.set_u32(a[0], 0x0102_eeee);
                Ret::default()
            });
            e.register_double(0x004f_3360, |e, a| {
                e.mem.set_u32(a[0], 0x0102_3360);
                Ret::default()
            });
            e.register_double(0x004f_7740, |e, a| {
                e.mem.set_u32(a[0], 0x0102_7740);
                Ret::default()
            });
            let region = patterned(e, 0x38);
            let data_ptr = if case.word(0) != 0 {
                patterned(e, 0xc)
            } else {
                0
            };
            e.mem.set_u32(region + 0x18, data_ptr);
            let points = match case.word(1) {
                0 => 0,
                1 => make_list(e, &[]),
                2 => {
                    let a = patterned(e, 0x28);
                    make_list(e, &[a])
                }
                _ => {
                    let a = patterned(e, 0x28);
                    let b = patterned(e, 0x28);
                    make_list(e, &[a, b])
                }
            };
            e.mem.set_u32(region + 0x1c, points);
            vec![region]
        })
        .run()
        .assert_same();
}

#[test]
fn region_data_list_deleting_destructor() {
    Diff::new(entry!(
        0x004f_09e0,
        u4::region_data_list_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family_with_doubles(&FORMS)
    .family_with_doubles(&draw_f::DRAW_F)
    .inputs(&[Input::Of(FLAGS)])
    .setup(|e, case| {
        install_alloc_doubles(e, 0);
        e.register_double(0x004f_3360, |e, a| {
            e.mem.set_u32(a[0], 0x0102_3360);
            Ret::default()
        });
        vec![patterned(e, 0xc), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn region_point_list_deleting_destructor() {
    Diff::new(entry!(
        0x004f_0a10,
        u4::region_point_list_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family_with_doubles(&FORMS)
    .family_with_doubles(&draw_f::DRAW_F)
    .inputs(&[Input::Of(FLAGS)])
    .setup(|e, case| {
        install_alloc_doubles(e, 0);
        e.register_double(0x004f_7740, |e, a| {
            e.mem.set_u32(a[0], 0x0102_7740);
            Ret::default()
        });
        vec![patterned(e, 0x28), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn region_save_form() {
    const VTABLE: u32 = 0x0301_0000;
    const SAVE_DATA_FN: u32 = 0x0301_0040;
    Diff::new(entry!(0x004f_0a40, u4::region_save_form(Ptr)))
        .family_with_doubles(&FORMS)
        .family(&pathing::PATHING)
        .family(&ai::AI)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Flag, Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            map_page(e, VTABLE);
            e.mem.set_u32(VTABLE + 4, SAVE_DATA_FN);
            e.register(SAVE_DATA_FN, |e, a| {
                e.mem.set_u32(a[0] + 4, 0x55aa_0001);
                Ret::default()
            });
            for addr in [0x0048_55a0, 0x0048_5910, 0x004f_77c0, 0x0048_5680] {
                e.register_double(addr, |_, _| Ret::default());
            }
            let region = patterned(e, 0x38);
            if case.word(0) != 0 {
                let world = patterned(e, 0x18);
                e.mem.set_u32(world + 0xc, 0x0013_579b);
                e.mem.set_u32(region + 0x20, world);
            } else {
                e.mem.set_u32(region + 0x20, 0);
            }
            let points = match case.word(1) {
                0 => 0,
                1 => make_list(e, &[]),
                _ => {
                    let a = patterned(e, 0x28);
                    let b = patterned(e, 0x28);
                    make_list(e, &[a, b])
                }
            };
            let datas = match case.word(2) {
                0 => 0,
                1 => make_list(e, &[]),
                _ => {
                    let a = patterned(e, 0x10);
                    let b = patterned(e, 0x10);
                    e.mem.set_u32(a, VTABLE);
                    e.mem.set_u32(b, VTABLE);
                    make_list(e, &[a, b])
                }
            };
            e.mem.set_u32(region + 0x1c, points);
            e.mem.set_u32(region + 0x18, datas);
            vec![region]
        })
        .run()
        .assert_same();
}

#[test]
fn region_copy() {
    Diff::new(entry!(0x004f_10d0, u4::region_copy(Ptr, u32) -> u32))
        .family_with_doubles(&FORMS)
        .family_with_doubles(&crt::CRT)
        .family_with_doubles(&draw_f::DRAW_F)
        .family(&pathing::PATHING)
        .family(&ai::AI)
        .family(&sky::SKY)
        .family(&leaf::LEAVES)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Flag, Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            map_page(e, REGION_DEFAULT_F28);
            e.set_global::<f32>(REGION_DEFAULT_F28, -1.0);
            install_polygon_globals(e);
            install_alloc_doubles(e, 0);
            install_list_helpers(e);
            e.register_double(0x0048_3370, |e, a| {
                e.mem.set_u32(a[0], 0x0102_0001);
                a[0].into_ret()
            });
            e.register_double(0x0048_5130, |_, _| Ret::default());
            e.register_double(0x004f_3470, |_, _| Ret::default());
            e.register(SET_FORM_TYPE, |e, a| {
                e.mem.set_u8(a[0] + 4, a[1] as u8);
                Ret::default()
            });
            let src = patterned(e, 0x38);
            let src_data = patterned(e, 0xc);
            e.mem.set_u32(src + 0x18, src_data);
            let poly_list = match case.word(1) {
                0 => 0,
                1 => make_list(e, &[]),
                _ => {
                    let p1 = make_polygon(e, &[(1.25, -0.75), (4.5, 2.25)], 1);
                    let p2 = make_polygon(e, &[(-2.5, 3.125)], 0);
                    make_list(e, &[p1, p2])
                }
            };
            e.mem.set_u32(src + 0x1c, poly_list);
            let target = if case.word(0) != 0 {
                let dst = patterned(e, 0x38);
                let dst_data = patterned(e, 0xc);
                let dst_pts = make_list(e, &[]);
                e.mem.set_u32(dst + 0x18, dst_data);
                e.mem.set_u32(dst + 0x1c, dst_pts);
                dst
            } else {
                0
            };
            vec![src, target]
        })
        .run()
        .assert_same();
}

#[test]
fn region_validate() {
    Diff::new(entry!(0x004f_11e0, u4::region_validate(Ptr) -> bool))
        .family_with_doubles(&FORMS)
        .family(&pathing::PATHING)
        .family(&leaf::LEAVES)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, case| {
            install_polygon_globals(e);
            install_list_helpers(e);
            let mode = case.word(0);
            e.register_double(0x004f_3610, move |_, _| (mode != 2).into_ret());
            let region = patterned(e, 0x38);
            let data = if mode == 1 { 0 } else { patterned(e, 0xc) };
            let pts = match mode {
                0 => 0,
                3 => make_list(e, &[]),
                4 => {
                    let valid =
                        make_polygon(e, &[(0.25, 0.25), (3.5, 0.75), (2.75, 4.25), (0.5, 3.5)], 0);
                    let valid2 = make_polygon(e, &[(-1.25, -1.5), (1.75, -1.25), (0.5, 2.25)], 0);
                    make_list(e, &[valid, valid2])
                }
                5 => {
                    let valid = make_polygon(e, &[(0.25, 0.25), (3.5, 0.75), (1.75, 3.25)], 0);
                    let too_short = make_polygon(e, &[(0.0, 0.0), (1.0, 1.0)], 0);
                    make_list(e, &[valid, too_short])
                }
                _ => {
                    let valid = make_polygon(e, &[(0.25, 0.25), (3.5, 0.75), (1.75, 3.25)], 0);
                    make_list(e, &[valid])
                }
            };
            e.mem.set_u32(region + 0x18, data);
            e.mem.set_u32(region + 0x1c, pts);
            vec![region]
        })
        .run()
        .assert_same();
}

#[test]
fn region_save_size() {
    Diff::new(entry!(0x004f_12b0, u4::region_save_size() -> u16))
        .family(&FORMS)
        .family(&extra_data::EXTRA_DATA)
        .inputs(&[Input::Of(&[0, 1, 7, 0x2000, 0x3fff])])
        .setup(|e, case| {
            map_page(e, TES_DATA_HANDLER);
            let handler = patterned(e, 0x200);
            let manager = patterned(e, 0x20);
            e.mem.set_u32(handler + 0x1d8, manager);
            e.set_global::<u32>(TES_DATA_HANDLER, handler);
            let count = case.word(0);
            e.register_double(LIST_COUNT_5AE380, move |_, _| count.into_ret());
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn polygon_add_point() {
    Diff::new(entry!(0x004f_7ca0, u4::polygon_add_point(Ptr, u32, u32) -> bool))
        .family(&FORMS)
        .family(&pathing::PATHING)
        .family(&sky::SKY)
        .family(&scene::SCENE)
        .family_with_doubles(&draw_f::DRAW_F)
        .family(&leaf::LEAVES)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, case| {
            install_polygon_globals(e);
            install_alloc_doubles(e, 0);
            install_list_helpers(e);
            let mode = case.word(0);
            let (poly, pt, dist) = match mode {
                0 => (make_polygon(e, &[], 0), 0, 1.5f32),
                1 => (make_polygon(e, &[], 0), make_point(e, -1.375, 2.625), 0.75),
                2 => (
                    make_polygon(e, &[(1.125, -0.375)], 0),
                    make_point(e, 1.375, -0.125),
                    3.25,
                ),
                3 => (
                    make_polygon(e, &[(0.0, 0.0), (4.25, 0.25), (4.0, 3.75)], 0),
                    make_point(e, 5.125, 1.75),
                    0.25,
                ),
                4 => (
                    make_polygon(e, &[(0.5, 0.25), (3.75, 0.5), (3.25, 4.125)], 0),
                    make_point(e, -0.625, 5.25),
                    0.5,
                ),
                _ => {
                    let p = make_polygon(e, &[(0.5, 0.25), (3.75, 0.5), (3.25, 4.125)], 0);
                    e.mem.set_f32(p + 0x10, -5.0);
                    e.mem.set_f32(p + 0x14, -5.0);
                    e.mem.set_f32(p + 0x18, 10.0);
                    e.mem.set_f32(p + 0x1c, 10.0);
                    (p, make_point(e, 0.25, 3.875), 0.125)
                }
            };
            vec![poly, pt, dist.to_bits()]
        })
        .run()
        .assert_same();
}

#[test]
fn polygon_clear() {
    Diff::new(entry!(0x004f_7dd0, u4::polygon_clear(Ptr)))
        .family(&FORMS)
        .family(&sky::SKY)
        .family(&scene::SCENE)
        .family_with_doubles(&draw_f::DRAW_F)
        .family(&leaf::LEAVES)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Flag, Input::Of(&[0, 1, 3])])
        .setup(|e, case| {
            install_polygon_globals(e);
            install_alloc_doubles(e, 0);
            install_list_helpers(e);
            let pts: Vec<(f32, f32)> = (0..case.word(1))
                .map(|i| (i as f32 * 1.375 - 0.5, i as f32 * -0.625 + 2.125))
                .collect();
            let poly = make_polygon(e, &pts, case.word(0) as u8);
            for offset in [0x10, 0x14, 0x18, 0x1c] {
                e.mem.set_u32(poly + offset, super::FILL);
            }
            vec![poly]
        })
        .run()
        .assert_same();
}

fn run_polygon_bound_diff(diff: Diff, cache_offset: u32, cached_val: f32) {
    diff.family(&FORMS)
        .family(&pathing::PATHING)
        .family(&leaf::LEAVES)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(move |e, case| {
            install_polygon_globals(e);
            let poly = match case.word(0) {
                0 => {
                    let p = make_polygon(e, &[(1.25, -2.5)], 0);
                    e.mem.set_f32(p + cache_offset, cached_val);
                    p
                }
                1 => make_polygon(e, &[], 0),
                _ => make_polygon(
                    e,
                    &[
                        (1.375, -2.625),
                        (-3.125, 4.875),
                        (2.75, 0.375),
                        (-0.5, -5.25),
                    ],
                    0,
                ),
            };
            vec![poly]
        })
        .run()
        .assert_same();
}

#[test]
fn polygon_min_x() {
    run_polygon_bound_diff(
        Diff::new(entry!(0x004f_7e80, u4::polygon_min_x(Ptr) -> f64)),
        0x10,
        -1.75,
    );
}

#[test]
fn polygon_max_x() {
    run_polygon_bound_diff(
        Diff::new(entry!(0x004f_7f10, u4::polygon_max_x(Ptr) -> f64)),
        0x18,
        9.375,
    );
}

#[test]
fn polygon_min_y() {
    run_polygon_bound_diff(
        Diff::new(entry!(0x004f_7fa0, u4::polygon_min_y(Ptr) -> f64)),
        0x14,
        -4.125,
    );
}

#[test]
fn polygon_max_y() {
    run_polygon_bound_diff(
        Diff::new(entry!(0x004f_8030, u4::polygon_max_y(Ptr) -> f64)),
        0x1c,
        7.625,
    );
}

#[test]
fn polygon_copy() {
    Diff::new(entry!(0x004f_80c0, u4::polygon_copy(Ptr, u32) -> u32))
        .family(&FORMS)
        .family(&ai::AI)
        .family(&scene::SCENE)
        .family_with_doubles(&crt::CRT)
        .family_with_doubles(&draw_f::DRAW_F)
        .family(&pathing::PATHING)
        .family(&sky::SKY)
        .family(&leaf::LEAVES)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Flag, Input::Flag, Input::Of(&[0, 1, 2, 3])])
        // A missing destination is dereferenced when allocation fails.
        .expect_stops(|case| case.word(1) == 0 && case.word(2) == 3)
        .setup(|e, case| {
            install_polygon_globals(e);
            install_alloc_doubles(e, u32::from(case.word(1) == 0 && case.word(2) == 3));
            install_list_helpers(e);
            let owns = case.word(0) as u8;
            let pts: &[(f32, f32)] = match case.word(2) {
                0 => &[(0.25, 0.5), (3.5, 0.75), (2.25, 4.125)],
                1 => &[(0.125, 0.25), (4.625, 3.75), (0.375, 4.25), (4.5, 0.125)],
                _ => &[(1.375, -2.625)],
            };
            let src = make_polygon(e, pts, owns);
            let target = if case.word(1) != 0 {
                make_polygon(e, &[], owns)
            } else {
                0
            };
            vec![src, target]
        })
        .run()
        .assert_same();
}

#[test]
fn polygon_is_valid() {
    Diff::new(entry!(0x004f_81e0, u4::polygon_is_valid(Ptr, u8) -> bool))
        .family(&FORMS)
        .family(&pathing::PATHING)
        .family(&leaf::LEAVES)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Flag, Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            install_polygon_globals(e);
            install_list_helpers(e);
            let pts: &[(f32, f32)] = match case.word(1) {
                0 => &[(0.5, 0.5), (2.25, 1.75)],
                1 => &[(0.25, 0.25), (3.75, 0.5), (1.5, 3.25)],
                2 => &[(0.25, 0.25), (3.75, 0.5), (3.5, 3.75), (0.125, 3.25)],
                _ => &[(0.25, 0.25), (3.75, 3.5), (3.5, 0.25), (0.125, 3.75)],
            };
            vec![make_polygon(e, pts, 0), case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn polygon_has_crossing() {
    Diff::new(entry!(0x004f_8220, u4::polygon_has_crossing(Ptr, u8) -> bool))
        .family(&FORMS)
        .family(&pathing::PATHING)
        .family(&leaf::LEAVES)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Flag, Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case| {
            install_polygon_globals(e);
            install_list_helpers(e);
            let pts: &[(f32, f32)] = match case.word(1) {
                0 => &[(0.0, 0.0), (2.5, 0.5), (1.25, 2.75)],
                1 => &[(0.25, 0.25), (3.75, 0.5), (3.5, 3.75), (0.125, 3.25)],
                2 => &[(0.25, 0.25), (3.75, 3.5), (3.5, 0.25), (0.125, 3.75)],
                3 => &[
                    (0.0, 0.0),
                    (4.5, 0.25),
                    (4.25, 3.5),
                    (2.0, -1.25),
                    (-0.5, 2.75),
                ],
                _ => &[
                    (0.25, 0.25),
                    (4.75, 0.5),
                    (5.25, 3.25),
                    (2.5, 5.125),
                    (-0.5, 2.75),
                ],
            };
            vec![make_polygon(e, pts, 0), case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn polygon_contains_point() {
    Diff::new(entry!(0x004f_8360, u4::polygon_contains_point(Ptr, u32) -> bool))
        .family(&FORMS)
        .family(&pathing::PATHING)
        .family(&leaf::LEAVES)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8])])
        .setup(|e, case| {
            install_polygon_globals(e);
            install_list_helpers(e);
            let shape = &[
                (0.25f32, 0.5f32),
                (5.75, 0.25),
                (4.25, 2.5),
                (6.125, 5.25),
                (0.75, 4.75),
            ];
            let (poly, pt) = match case.word(0) {
                0 => (make_polygon(e, shape, 0), 0),
                1 => (
                    make_polygon(e, &[(0.0, 0.0), (2.0, 2.0)], 0),
                    make_point(e, 1.0, 1.0),
                ),
                2 => (make_polygon(e, shape, 0), make_point(e, -1.25, 2.0)),
                3 => (make_polygon(e, shape, 0), make_point(e, 7.5, 2.0)),
                4 => (make_polygon(e, shape, 0), make_point(e, 2.0, -0.5)),
                5 => (make_polygon(e, shape, 0), make_point(e, 2.0, 6.25)),
                6 => (make_polygon(e, shape, 0), make_point(e, 2.375, 2.125)),
                7 => (make_polygon(e, shape, 0), make_point(e, 5.375, 2.5)),
                _ => (make_polygon(e, shape, 0), make_point(e, 1.125, 3.625)),
            };
            vec![poly, pt]
        })
        .run()
        .assert_same();
}

#[test]
fn polygon_edge_scale() {
    Diff::new(entry!(0x004f_8560, u4::polygon_edge_scale(Ptr, u32, u32) -> f64))
        .family(&FORMS)
        .family_with_doubles(&crt::CRT)
        .family_with_doubles(&draw_f::DRAW_F)
        .family(&pathing::PATHING)
        .family(&leaf::LEAVES)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
        // The cache store still runs after a failed allocation.
        .expect_stops(|case| case.word(0) == 7)
        .setup(|e, case| {
            install_polygon_globals(e);
            super::trig_fixture::install_trig(e);
            e.register(0x0040_eb10, |_, a| {
                let [left, right, tolerance] = [a[0], a[1], a[2]].map(f32::from_bits);
                ((left - right).abs() <= tolerance).into_ret()
            });
            install_alloc_doubles(e, u32::from(case.word(0) == 7));
            install_list_helpers(e);
            // Non-convex dart shape exercises c <= t, t <= 0, and interior projection.
            let shape = &[
                (0.25f32, 0.25f32),
                (10.75, 0.5),
                (6.25, 4.75),
                (10.5, 9.25),
                (0.5, 9.5),
            ];
            let poly = make_polygon(e, shape, 0);
            let mode = case.word(0);
            let (pt, radius) = match mode {
                0 => {
                    let pt = make_point(e, 3.375, 4.125);
                    let cache = patterned(e, 0x10);
                    e.mem.set_f32(cache, 3.375);
                    e.mem.set_f32(cache + 4, 4.125);
                    e.mem.set_f32(cache + 8, 5.5);
                    e.mem.set_f32(cache + 0xc, 0.625);
                    e.mem.set_u32(poly + 8, cache);
                    (pt, 5.5f32)
                }
                1 => {
                    let pt = make_point(e, 3.375, 4.125);
                    let cache = patterned(e, 0x10);
                    e.mem.set_f32(cache, 1.0);
                    e.mem.set_f32(cache + 4, 1.0);
                    e.mem.set_f32(cache + 8, 2.0);
                    e.mem.set_f32(cache + 0xc, 0.25);
                    e.mem.set_u32(poly + 8, cache);
                    (pt, 5.75f32)
                }
                2 => (0, 3.5f32),
                3 => (make_point(e, 15.25, 4.5), 3.5f32),
                4 => (make_point(e, 3.375, 4.125), 0.75f32),
                5 => (make_point(e, 3.375, 4.125), 1.5f32),
                _ => (make_point(e, 5.625, 4.625), 7.375f32),
            };
            vec![poly, pt, radius.to_bits()]
        })
        .run()
        .assert_same();
}

#[test]
fn polygon_cache_point_construct() {
    Diff::new(entry!(0x004f_87e0, u4::polygon_cache_point_construct(Ptr) -> Ptr))
        .family(&FORMS)
        .family(&leaf::LEAVES)
        .control_words(ROUNDING_BY_THREAD)
        .setup(|e, _| vec![patterned(e, 0x10)])
        .run()
        .assert_same();
}

#[test]
fn addon_map_lookup_value() {
    Diff::new(entry!(0x004f_8a30, u4::addon_map_lookup_value(Ptr, u32) -> u32))
        .family(&FORMS)
        .family_with_doubles(&dispatch::DISPATCH)
        .inputs(&[Input::Of(&[0, 17, 42])])
        .setup(|e, case| {
            e.register_double(0x0085_3130, |e, a| {
                if a[1] == 42 {
                    e.mem.set_u32(a[2], 0x1234_abcd);
                    1u32.into_ret()
                } else {
                    0u32.into_ret()
                }
            });
            vec![patterned(e, 0x120), case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn addon_map_get_at() {
    Diff::new(entry!(0x004f_8a90, u4::addon_map_get_at(Ptr, u32, u32) -> u8))
        .family(&FORMS)
        .family_with_doubles(&dispatch::DISPATCH)
        .inputs(&[Input::Of(&[0, 7, 99])])
        .setup(|e, case| {
            e.register_double(0x0085_3130, |e, a| {
                if a[1] == 99 {
                    e.mem.set_u32(a[2], 0xfeed_face);
                    1u32.into_ret()
                } else {
                    0u32.into_ret()
                }
            });
            vec![patterned(e, 0x120), case.word(0), patterned(e, 4)]
        })
        .run()
        .assert_same();
}

#[test]
fn addon_set_name_buffer() {
    Diff::new(entry!(0x004f_8ac0, u4::addon_set_name_buffer(Ptr, u32)))
        .family(&FORMS)
        .family(&crt::CRT)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            let obj = patterned(e, 0x110);
            let text = if case.word(0) != 0 {
                let s = patterned(e, 0x20);
                e.mem.write(s, b"AddonNode_07\0");
                s
            } else {
                0
            };
            vec![obj, text]
        })
        .run()
        .assert_same();
}

#[test]
fn addon_node_construct() {
    Diff::new(entry!(0x004f_8b00, u4::addon_node_construct(Ptr) -> Ptr))
        .family_with_doubles(&FORMS)
        .family(&crt::CRT)
        .setup(|e, _| {
            e.register_double(0x0050_e820, |e, a| {
                e.mem.set_u32(a[0], 0x0102_e820);
                a[0].into_ret()
            });
            e.register_double(0x0048_a3d0, |e, a| {
                e.mem.set_u32(a[0], 0x0102_a3d0);
                a[0].into_ret()
            });
            e.register(SET_FORM_TYPE, |e, a| {
                e.mem.set_u8(a[0] + 4, a[1] as u8);
                Ret::default()
            });
            vec![patterned(e, 0x64)]
        })
        .run()
        .assert_same();
}

#[test]
fn addon_node_deleting_destructor() {
    Diff::new(entry!(0x004f_8b90, u4::addon_node_deleting_destructor(Ptr, u32) -> Ptr))
        .family_with_doubles(&FORMS)
        .family_with_doubles(&draw_f::DRAW_F)
        .inputs(&[Input::Of(FLAGS), Input::Flag])
        .setup(|e, case| {
            map_page(e, TES_DATA_HANDLER);
            let handler = if case.word(1) != 0 {
                patterned(e, 0x40)
            } else {
                0
            };
            e.set_global::<u32>(TES_DATA_HANDLER, handler);
            install_alloc_doubles(e, 0);
            for addr in [0x0046_1930, 0x0048_a490, 0x0050_e9f0] {
                e.register_double(addr, |_, _| Ret::default());
            }
            vec![patterned(e, 0x64), case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn addon_node_destruct() {
    Diff::new(entry!(0x004f_8bc0, u4::addon_node_destruct(Ptr)))
        .family_with_doubles(&FORMS)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            map_page(e, TES_DATA_HANDLER);
            let handler = if case.word(0) != 0 {
                patterned(e, 0x40)
            } else {
                0
            };
            e.set_global::<u32>(TES_DATA_HANDLER, handler);
            for addr in [0x0046_1930, 0x0048_a490, 0x0050_e9f0] {
                e.register_double(addr, |_, _| Ret::default());
            }
            vec![patterned(e, 0x64)]
        })
        .run()
        .assert_same();
}

#[test]
fn addon_node_clear_fields() {
    Diff::new(entry!(0x004f_8c50, u4::addon_node_clear_fields(Ptr)))
        .family(&FORMS)
        .family(&crt::CRT)
        .setup(|e, _| vec![patterned(e, 0x64)])
        .run()
        .assert_same();
}

#[test]
fn flag_bit_20_at_24() {
    Diff::new(entry!(0x0050_2180, u4::flag_bit_20_at_24(Ptr) -> bool))
        .family(&FORMS)
        .inputs(&[Input::Of(&[0x00, 0x1f, 0x20, 0xdf, 0xff])])
        .setup(|e, case| {
            let obj = patterned(e, 0x28);
            e.mem.set_u8(obj + 0x24, case.word(0) as u8);
            vec![obj]
        })
        .run()
        .assert_same();
}

#[test]
fn flag_bit_0_at_8() {
    Diff::new(entry!(0x0050_21a0, u4::flag_bit_0_at_8(Ptr) -> bool))
        .family(&FORMS)
        .inputs(&[Input::Of(&[0x00, 0x01, 0x02, 0xfe, 0xff])])
        .setup(|e, case| {
            let obj = patterned(e, 0x10);
            e.mem.set_u8(obj + 8, case.word(0) as u8);
            vec![obj]
        })
        .run()
        .assert_same();
}

#[test]
fn ammo_load() {
    const VTABLE: u32 = 0x0302_0000;
    const SET_EDID_FN: u32 = 0x0302_1000;
    const LOAD_OBND_FN: u32 = 0x0302_1010;
    const TAGS: &[u32] = &[
        0x4c4c_5546, // FULL
        0x4c44_4f4d, // MODL
        0x4444_4f4d, // MODD
        0x4453_4f4d, // MOSD
        0x5444_4f4d, // MODT
        0x3254_4144, // DAT2
        0x4154_4144, // DATA
        0x4449_4445, // EDID
        0x444e_424f, // OBND
        0x4454_5344, // DSTD
        0x5453_4544, // DEST
        0x4952_4353, // SCRI
        0x4c49_4352, // RCIL
        0x4e4f_4349, // ICON
        0x4f43_494d, // MICO
        0x5344_4f4d, // MODS
        0x4d41_4e4f, // ONAM
        0x4d41_4e51, // QNAM
        0x4d41_4e59, // YNAM
        0x4d41_4e5a, // ZNAM
        0x5858_5858, // unknown
    ];
    Diff::new(entry!(0x0050_2cd0, u4::ammo_load(Ptr, Ptr) -> bool))
        .family_with_doubles(&FORMS)
        .family_with_doubles(&engine_typed::archives::ARCHIVES)
        .family(&extra_data::EXTRA_DATA)
        .family(&leaf::LEAVES)
        .family_with_doubles(&ai::AI)
        .family_with_doubles(&scene::SCENE)
        .family_with_doubles(&magic::MAGIC)
        .family(&cell_refs::CELL_REFS)
        .family(&crt::CRT)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            map_page(e, VTABLE);
            e.mem.set_u32(VTABLE + 0x134, SET_EDID_FN);
            e.mem.set_u32(VTABLE + 0xe0, LOAD_OBND_FN);
            e.register(SET_EDID_FN, |_, _| Ret::default());
            e.register(LOAD_OBND_FN, |_, _| Ret::default());
            for addr in [LOAD_MODEL_CHUNK, UNPACK_TEXTURE_SWAP, LOAD_TEXTURE_CHUNK] {
                e.register(addr, |_, _| Ret::default());
            }
            for addr in [
                0x0047_0470,
                0x0048_5110,
                0x0048_4ab0,
                0x0048_7050,
                0x0048_61f0,
                0x0047_81e0,
                0x0048_cd90,
                0x0090_5820,
                0x0047_a290,
                0x0040_37f0,
            ] {
                e.register_double(addr, |_, _| Ret::default());
            }
            let ammo = patterned(e, 0x100);
            e.mem.set_u32(ammo, VTABLE);
            let file = e.mem.alloc(0x410);
            let mode = case.word(0);
            let swapped = u8::from(mode == 3);
            e.mem.set_u8(file + 0x299, swapped);
            e.mem.set_u16(file + 0x290, 0x000f);
            let (kind, tags) = match mode {
                0 => (0x28, vec![]),
                1 => (0x29, vec![]),
                _ => (0x29, TAGS.to_vec()),
            };
            chunks::record(e, file, kind, tags, 0x14);
            chunks::read_data(e, |e, a| {
                for i in 0..a[2] {
                    e.mem.set_u8(a[1] + i, ((i * 7 + 0x31) & 0x7f) as u8);
                }
                if a[2] > 0 {
                    e.mem.set_u8(a[1] + a[2] - 1, 0);
                }
                Ret::default()
            });
            vec![ammo, file]
        })
        .run()
        .assert_same();
}

#[test]
fn ammo_swap_data() {
    Diff::new(entry!(0x0050_3210, u4::ammo_swap_data(Ptr)))
        .family(&FORMS)
        .family(&crt::CRT)
        .inputs(&[Input::Of(&[0x1234_5678, 0xdead_beef, 0x0000_0001])])
        .setup(|e, case| {
            let block = patterned(e, 0x10);
            e.mem.set_u32(block, case.word(0));
            vec![block]
        })
        .run()
        .assert_same();
}

#[test]
fn ammo_swap_dat2() {
    Diff::new(entry!(0x0050_3240, u4::ammo_swap_dat2(Ptr)))
        .family(&FORMS)
        .family(&crt::CRT)
        .inputs(&[Input::Of(&[0x1234_5678, 0x89ab_cdef])])
        .setup(|e, case| {
            let block = patterned(e, 0x18);
            e.mem.set_u32(block + 8, case.word(0));
            e.mem.set_u32(block + 0x10, case.word(0).rotate_left(13));
            vec![block]
        })
        .run()
        .assert_same();
}

#[test]
fn form_deleting_destructor_5cf0() {
    Diff::new(entry!(0x0050_5cf0, u4::form_deleting_destructor_5cf0(Ptr, u32) -> Ptr))
        .family_with_doubles(&FORMS)
        .family_with_doubles(&draw_f::DRAW_F)
        .inputs(&[Input::Of(FLAGS)])
        .setup(|e, case| {
            install_alloc_doubles(e, 0);
            e.register_double(0x0048_e2e0, |e, a| {
                e.mem.set_u32(a[0], 0x0102_e2e0);
                Ret::default()
            });
            e.register_double(0x0048_3630, |e, a| {
                e.mem.set_u32(a[0], 0x0102_3630);
                Ret::default()
            });
            vec![patterned(e, 0x178), case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn form_destruct_5d20() {
    Diff::new(entry!(0x0050_5d20, u4::form_destruct_5d20(Ptr)))
        .family_with_doubles(&FORMS)
        .setup(|e, _| {
            e.register_double(0x0048_e2e0, |e, a| {
                e.mem.set_u32(a[0], 0x0102_e2e0);
                Ret::default()
            });
            e.register_double(0x0048_3630, |e, a| {
                e.mem.set_u32(a[0], 0x0102_3630);
                Ret::default()
            });
            vec![patterned(e, 0x178)]
        })
        .run()
        .assert_same();
}

#[test]
fn form_init_debris() {
    Diff::new(entry!(0x0050_5dd0, u4::form_init_debris(Ptr)))
        .family_with_doubles(&FORMS)
        .family_with_doubles(&dispatch::DISPATCH)
        .family_with_doubles(&ai::AI)
        .family_with_doubles(&crt::CRT)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let mode = case.word(0);
            let form = patterned(e, 0x200);
            e.register_double(0x0040_13e0, move |_, _| (mode == 0).into_ret());
            e.register_double(0x005a_29b0, move |_, _| {
                if mode == 2 { 0x0000_1234u32 } else { 0 }.into_ret()
            });
            e.register_double(0x0048_4e60, |_, _| 0x0088_0010u32.into_ret());
            e.register_double(0x0048_5d50, |e, a| {
                let id = e.mem.u32(a[0]);
                e.mem.set_u32(a[0], id | 0x0200_0000);
                Ret::default()
            });
            e.register_double(0x0048_39c0, |_, a| (a[0] ^ 0x0055_0000).into_ret());
            e.register_double(0x00ec_43fb, |_, a| (a[0] + 0x10).into_ret());
            e.register_double(0x0050_5e50, |e, a| {
                e.mem.set_u32(a[0] + 0x1c, a[1]);
                Ret::default()
            });
            e.register_double(0x0048_4ab0, |e, a| {
                e.mem.set_u8(a[0] + 8, a[1] as u8);
                Ret::default()
            });
            vec![form]
        })
        .run()
        .assert_same();
}

#[test]
fn set_float_b0() {
    Diff::new(entry!(0x0050_7610, u4::set_float_b0(Ptr, f32)))
        .family(&FORMS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::F32])
        .setup(|e, case| vec![patterned(e, 0xc0), case.f32(0).to_bits()])
        .run()
        .assert_same();
}

#[test]
fn set_float_c0() {
    Diff::new(entry!(0x0050_76c0, u4::set_float_c0(Ptr, f32)))
        .family(&FORMS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::F32])
        .setup(|e, case| vec![patterned(e, 0xd0), case.f32(0).to_bits()])
        .run()
        .assert_same();
}

#[test]
fn set_float_fc() {
    Diff::new(entry!(0x0050_7700, u4::set_float_fc(Ptr, f32)))
        .family(&FORMS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::F32])
        .setup(|e, case| vec![patterned(e, 0x108), case.f32(0).to_bits()])
        .run()
        .assert_same();
}
