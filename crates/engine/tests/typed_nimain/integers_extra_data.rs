//! Differential tests for `NiIntegersExtraData` (`00a998e0`, `00a999b0`, `00a99b20`).

use super::math_world::{all_viewer_doubles, make_viewer_strings, object_world};
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{flags, integers_extra_data, texture_data, NIMAIN};

const NI_NEW: u32 = 0x00aa_13e0;
const NI_ALLOC: u32 = 0x00aa_1070;
const CLONE_MAP_SET_AT: u32 = 0x00b5_7ea0;
const STRINGS_SET_AT: u32 = 0x0096_ae90;

fn make_integers(e: &mut Engine, values: Option<&[u32]>, count: u32) -> u32 {
    let this = e.mem.alloc(0x14);
    e.mem.set_u32(this + 0x0c, count);
    if let Some(vals) = values {
        let block = e.mem.alloc((vals.len() as u32 * 4).max(4));
        for (i, &v) in vals.iter().enumerate() {
            e.mem.set_u32(block + 4 * i as u32, v);
        }
        e.mem.set_u32(this + 0x10, block);
    }
    this
}

#[test]
fn integers_extra_data_equality_clone_and_viewer_strings() {
    Diff::new(entry!(
        0x00a9_98e0,
        integers_extra_data::is_equal(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .setup(|e, c| {
        let (a, b) = match c.word(0) {
            0 => (make_integers(e, Some(&[7, 9]), 2), 0),
            1 => (
                make_integers(e, Some(&[7, 9]), 2),
                make_integers(e, Some(&[7]), 1),
            ),
            2 => (
                make_integers(e, Some(&[7, 9]), 2),
                make_integers(e, None, 2),
            ),
            3 => (
                make_integers(e, None, 2),
                make_integers(e, Some(&[7, 9]), 2),
            ),
            4 => (make_integers(e, None, 0), make_integers(e, None, 0)),
            5 => (
                make_integers(e, Some(&[7, 9]), 2),
                make_integers(e, Some(&[7, 10]), 2),
            ),
            _ => (
                make_integers(e, Some(&[7, 9]), 2),
                make_integers(e, Some(&[7, 9]), 2),
            ),
        };
        vec![a, b]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_99b0,
        integers_extra_data::create_clone(Ptr, Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_NEW, NI_ALLOC, CLONE_MAP_SET_AT])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .expect_stops(|c| c.word(0) == 0)
    .setup(|e, c| {
        object_world(e);
        let ok = c.word(0) != 0;
        e.register_double(NI_NEW, move |e, a| {
            if ok { e.mem.alloc(a[0]) } else { 0 }.into_ret()
        });
        e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
        e.register(CLONE_MAP_SET_AT, |_, _| Ret::default());
        vec![make_integers(e, Some(&[5]), 1), e.mem.alloc(0x10)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_9b20,
        integers_extra_data::get_viewer_strings(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[STRINGS_SET_AT, 0x00aa_1070])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        object_world(e);
        all_viewer_doubles(e);
        let this = match c.word(0) {
            0 => make_integers(e, None, 0),
            1 => make_integers(e, Some(&[7, 9]), 2),
            _ => make_integers(e, Some(&[0x11, 0x22, 0x33]), 3),
        };
        let strings = make_viewer_strings(e, if c.word(0) == 2 { 2 } else { 12 }, 4);
        if c.word(0) == 2 {
            e.register(0x0096_ad30, |e, a| {
                let new_buf = e.mem.alloc(a[1] * 4 + 4);
                e.mem.set_u32(a[0] + 4, new_buf);
                e.mem.set_u16(a[0] + 8, a[1] as u16);
                Ret::default()
            });
        }
        vec![this, strings]
    })
    .run()
    .assert_same();
}

fn tag_world(e: &mut Engine) {
    object_world(e);
    e.map(0x0120_2000, 0x3000);
    for global in [0x0120_43a0, 0x0120_43ac, 0x0120_2ddc, 0x0120_4374] {
        let cell = e.mem.alloc(4);
        let pool = e.mem.alloc(16);
        e.mem.set_u32(pool, 3);
        e.mem.set_u32(cell, pool + 8);
        e.mem.set_u32(global, cell);
    }
}

#[test]
fn array_tags_and_factory() {
    use engine_typed::particles::{array_tags, PARTICLES};
    let init_tag = |e: &mut Engine, c: &Case| {
        tag_world(e);
        let ok = c.word(0) != 0;
        e.register_double(0x00aa_3e40, move |e, a| {
            if ok { e.mem.alloc(a[1]) } else { 0 }.into_ret()
        });
        e.register(0x00a5_b690, |_, a| a[0].into_ret());
        vec![]
    };
    Diff::new(entry!(0x00c5_f240, texture_data::init_name()))
        .family(&NIMAIN)
        .inputs(&[Input::Flag])
        .setup(init_tag)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c4_3500, flags::init_name()))
        .family(&NIMAIN)
        .inputs(&[Input::Flag])
        .setup(init_tag)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c6_16c0, array_tags::init_weights()))
        .family(&PARTICLES)
        .inputs(&[Input::Flag])
        .setup(init_tag)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c6_18f0, array_tags::init_points()))
        .family(&PARTICLES)
        .inputs(&[Input::Flag])
        .setup(init_tag)
        .run()
        .assert_same();
    let release_tag = |e: &mut Engine, c: &Case| {
        tag_world(e);
        for g in [0x0120_43a0, 0x0120_43ac, 0x0120_2ddc, 0x0120_4374] {
            match c.word(0) {
                0 => e.mem.set_u32(g, 0),
                1 => e.mem.set_u32(e.mem.u32(g), 0),
                _ => {}
            }
        }
        e.register(0x00aa_4060, |e, a| {
            e.mem.set_u32(a[1], 0xdead_beef);
            Ret::default()
        });
        vec![]
    };
    Diff::new(entry!(0x00c5_f2e0, texture_data::release_name()))
        .family(&NIMAIN)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(release_tag)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c4_35a0, flags::release_name()))
        .family(&NIMAIN)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(release_tag)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c6_1760, array_tags::release_weights()))
        .family(&PARTICLES)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(release_tag)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c6_1990, array_tags::release_points()))
        .family(&PARTICLES)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(release_tag)
        .run()
        .assert_same();
    let new_tag = |e: &mut Engine, c: &Case| {
        tag_world(e);
        let ok = c.word(0) != 0;
        if !ok {
            e.map(0, 0x1000);
        }
        e.register_double(NI_NEW, move |e, a| {
            if ok { e.mem.alloc(a[0]) } else { 0 }.into_ret()
        });
        vec![]
    };
    Diff::new(entry!(0x00c5_eed0, texture_data::create() -> Ptr))
        .family(&NIMAIN)
        .goes_by_address(&[NI_NEW, 0x0075_3070])
        .inputs(&[Input::Flag])
        .setup(new_tag)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c4_3190, flags::create() -> u32))
        .family(&NIMAIN)
        .goes_by_address(&[NI_NEW])
        .inputs(&[Input::Flag])
        .setup(new_tag)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c6_1510, array_tags::create_weights() -> u32))
        .family(&PARTICLES)
        .family(&NIMAIN)
        .goes_by_address(&[NI_NEW])
        .inputs(&[Input::Flag])
        .setup(new_tag)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c6_1850, array_tags::create_point_marker() -> Ptr))
        .family(&PARTICLES)
        .family(&NIMAIN)
        .goes_by_address(&[NI_NEW])
        .inputs(&[Input::Flag])
        .setup(new_tag)
        .run()
        .assert_same();
    let name_tag = |e: &mut Engine, c: &Case| {
        tag_world(e);
        let obj = make_integers(e, Some(&[9]), 1);
        if c.word(0) != 0 {
            e.mem.set_u32(obj + 8, e.mem.u32(e.mem.u32(0x0120_43a0)));
        }
        vec![obj]
    };
    Diff::new(entry!(0x00c4_3070, flags::destruct(Ptr)))
        .family(&NIMAIN)
        .inputs(&[Input::Flag])
        .setup(name_tag)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c4_3470, flags::name(Ptr)))
        .family(&NIMAIN)
        .inputs(&[Input::Flag])
        .setup(name_tag)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c4_2f70, flags::construct(Ptr) -> Ptr))
        .family(&NIMAIN)
        .inputs(&[Input::Flag])
        .setup(name_tag)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c6_12b0, array_tags::construct(Ptr) -> Ptr))
        .family(&PARTICLES)
        .family(&NIMAIN)
        .inputs(&[Input::Flag])
        .setup(name_tag)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c6_1610, array_tags::name_weights(Ptr)))
        .family(&PARTICLES)
        .family(&NIMAIN)
        .inputs(&[Input::Flag])
        .setup(name_tag)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c6_1330, array_tags::construct_with_values(Ptr, u32, u32) -> Ptr))
        .family(&PARTICLES)
        .family(&NIMAIN)
        .goes_by_address(&[0x00a9_9980])
        .inputs(&[Input::Of(&[0, 3])])
        .setup(|e, c| {
            tag_world(e);
            let values = make_integers(e, Some(&[3, 9, 8]), 3);
            e.register(0x00aa_10f0, |_, _| Ret::default());
            e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0]).into_ret());
            vec![e.mem.alloc(0x14), c.word(0), e.mem.u32(values + 0x10)]
        })
        .goes_by_address(&[0x00aa_10f0, 0x00aa_1070])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c6_13a0, array_tags::destruct(Ptr)))
        .family(&PARTICLES)
        .family(&NIMAIN)
        .goes_by_address(&[0x00aa_10f0])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            tag_world(e);
            e.register(0x00aa_10f0, |_, _| Ret::default());
            vec![if c.word(0) == 0 {
                make_integers(e, None, 0)
            } else {
                make_integers(e, Some(&[7, 19]), 2)
            }]
        })
        .run()
        .assert_same();
}

#[test]
fn array_data() {
    use super::math_world::{
        make_stream, register_stream_doubles, FAKE_STREAM_REG_OBJ, FAKE_STREAM_REG_STR,
    };
    use engine_typed::{
        animation::ANIMATION,
        particles::{array_tags, PARTICLES},
        scene::SCENE,
    };
    let copy_tag = |e: &mut Engine, c: &Case| {
        tag_world(e);
        e.register(CLONE_MAP_SET_AT, |_, _| Ret::default());
        e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0]).into_ret());
        let obj = make_integers(e, Some(&[2, 5, 11]), c.word(0));
        e.mem.set_u32(obj + 8, e.mem.u32(e.mem.u32(0x0120_43ac)));
        vec![obj, make_integers(e, Some(&[9]), 1), e.mem.alloc(0x10)]
    };
    Diff::new(entry!(0x00c6_1430, array_tags::copy_weights(Ptr, Ptr, Ptr)))
        .family(&PARTICLES)
        .family(&NIMAIN)
        .goes_by_address(&[CLONE_MAP_SET_AT, NI_ALLOC])
        .inputs(&[Input::Of(&[0, 3])])
        .setup(copy_tag)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00c6_1830,
        array_tags::copy_point_marker(Ptr, Ptr, u32)
    ))
    .family(&PARTICLES)
    .family(&NIMAIN)
    .goes_by_address(&[CLONE_MAP_SET_AT, NI_ALLOC])
    .inputs(&[Input::Of(&[0, 3])])
    .setup(copy_tag)
    .run()
    .assert_same();
    Diff::new(entry!(0x00c6_14e0, array_tags::equal(Ptr, Ptr) -> u8))
        .family(&PARTICLES)
        .family(&NIMAIN)
        .inputs(&[Input::Of(&[0, 3, 9])])
        .setup(|e, c| {
            let other = if c.word(0) == 0 {
                0
            } else {
                make_integers(e, Some(&[1, c.word(0)]), 2)
            };
            vec![make_integers(e, Some(&[1, 3]), 2), other]
        })
        .run()
        .assert_same();
    let stream_tag = |e: &mut Engine, c: &Case| {
        tag_world(e);
        register_stream_doubles(e);
        let stream = make_stream(e, c.word(0), 0, 0x0341_1020, 0);
        e.register(0x0341_1020, |_, a| a[2].into_ret());
        e.register(0x00a6_3430, |_, _| 0x1600u32.into_ret());
        for (slot, result) in [
            (FAKE_STREAM_REG_OBJ, c.word(1)),
            (FAKE_STREAM_REG_STR, c.word(2)),
        ] {
            e.register_double(slot, move |_, _| result.into_ret());
        }
        vec![make_integers(e, Some(&[0x7f80_0001, 5, 8]), 3), stream]
    };
    Diff::new(entry!(0x00c6_1470, array_tags::link(Ptr, Ptr)))
        .family(&PARTICLES)
        .family(&NIMAIN)
        .family(&ANIMATION)
        .family(&SCENE)
        .inputs(&[Input::Of(&[0, 0x1401_0001]), Input::Flag, Input::Flag])
        .setup(stream_tag)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c6_1490, array_tags::register(Ptr, Ptr) -> bool))
        .family(&PARTICLES)
        .family(&NIMAIN)
        .family(&ANIMATION)
        .family(&SCENE)
        .inputs(&[Input::Of(&[0, 0x1401_0001]), Input::Flag, Input::Flag])
        .setup(stream_tag)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c6_14c0, array_tags::save(Ptr, Ptr)))
        .family(&PARTICLES)
        .family(&NIMAIN)
        .family(&ANIMATION)
        .family(&SCENE)
        .inputs(&[Input::Of(&[0, 0x1401_0001]), Input::Flag, Input::Flag])
        .setup(stream_tag)
        .run()
        .assert_same();
}

#[test]
fn named_data_lookup() {
    use engine_typed::{
        animation::ANIMATION,
        particles::{array_tags, PARTICLES},
        scene::SCENE,
    };
    let object = |e: &mut Engine, c: &Case, global: u32| {
        tag_world(e);
        let obj = e.mem.alloc(0x18);
        let extra = e.mem.alloc(0x14);
        let vt = e.mem.alloc(12);
        let table = e.mem.alloc(4);
        e.mem.set_u32(table, extra);
        e.mem.set_u32(obj + 0x10, table);
        e.mem.set_u16(obj + 0x14, u16::from(c.word(0) > 1));
        e.mem.set_u32(extra + 8, e.mem.u32(e.mem.u32(global)));
        e.mem.set_u32(extra, vt);
        e.mem.set_u32(vt + 8, 0x0341_1100);
        let base = if c.word(0) == 2 { 0 } else { global + 4 };
        let rtti = if c.word(0) == 3 {
            base
        } else {
            super::math_world::make_rtti(e, b"Derived", base)
        };
        e.register_double(0x0341_1100, move |_, _| rtti.into_ret());
        e.mem.set_u32(extra + 0xc, 0x8000_010a);
        if c.word(0) == 0 {
            0
        } else {
            obj
        }
    };
    let cases = &[Input::Of(&[0, 1, 2, 3, 4])];
    Diff::new(entry!(0x00c4_3490, flags::lookup(Ptr) -> Ptr))
        .family(&NIMAIN)
        .family(&SCENE)
        .inputs(cases)
        .setup(move |e, c| vec![object(e, c, 0x0120_2ddc)])
        .goes_by_address(&[0x00a6_2660])
        .run()
        .assert_same();
    Diff::new(entry!(0x0062_4b70, flags::find(Ptr, u32) -> u32))
        .family(&NIMAIN)
        .family(&SCENE)
        .family(&engine_typed::cell_refs::CELL_REFS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Of(&[4, 0x8000_000a])])
        .setup(move |e, c| vec![object(e, c, 0x0120_2ddc), c.word(1)])
        .goes_by_address(&[0x00a6_2660])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c6_1630, array_tags::find_weights(Ptr) -> Ptr))
        .family(&PARTICLES)
        .family(&SCENE)
        .family(&ANIMATION)
        .inputs(cases)
        .setup(move |e, c| vec![object(e, c, 0x0120_43a0)])
        .run()
        .assert_same();
}

#[test]
fn flag_values() {
    Diff::new(entry!(0x00c4_2ff0, flags::construct_with_value(Ptr, u32) -> Ptr))
        .family(&NIMAIN)
        .inputs(&[Input::Of(&[0, 0x8000_0103])])
        .setup(|e, c| {
            tag_world(e);
            vec![make_integers(e, None, 11), c.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a9_9d00, flags::delete_integer(Ptr, u32) -> Ptr))
        .family(&NIMAIN)
        .goes_by_address(&[0x00aa_1460])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            tag_world(e);
            e.register(0x00aa_1460, |e, a| {
                assert_eq!(a[1], 0x10);
                e.mem.set_u32(a[0], 0xdead_beef);
                Ret::default()
            });
            vec![make_integers(e, None, 11), c.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00c4_3160, flags::equal(Ptr, Ptr) -> u8))
        .family(&NIMAIN)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            let other = match c.word(0) {
                0 => 0,
                1 => make_integers(e, None, 0x8010),
                _ => make_integers(e, None, 0x8110),
            };
            vec![make_integers(e, None, 0x8010), other]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00c4_30b0, flags::copy_members(Ptr, Ptr, Ptr)))
        .family(&NIMAIN)
        .family_with_doubles(&engine_typed::dispatch::DISPATCH)
        .setup(|e, _| {
            tag_world(e);
            let cloning = e.mem.alloc(0x10);
            let map = super::math_world::make_pointer_map(e, &[]);
            e.mem.set_u32(cloning, map);
            vec![
                make_integers(e, None, 0x102),
                make_integers(e, None, 0x55),
                cloning,
            ]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00c4_3220, flags::viewer(Ptr, Ptr)))
        .family(&NIMAIN)
        .family_with_doubles(&engine_typed::dispatch::DISPATCH)
        .family_with_doubles(&engine_typed::ai::AI)
        .goes_by_address(&[STRINGS_SET_AT, NI_ALLOC, 0x0096_a610])
        .inputs(&[Input::Of(&[0x15a, 0xa5])])
        .setup(|e, c| {
            tag_world(e);
            all_viewer_doubles(e);
            e.map(0x010c_1000, 0x1000);
            e.mem.set_u32(0x0120_2de0, 0x5151_0000);
            e.mem.set_u32(0x011f_5f2c, 0x5151_0004);
            vec![
                make_integers(e, None, c.word(0)),
                make_viewer_strings(e, 5, 3),
            ]
        })
        .run()
        .assert_same();
}

#[test]
fn flag_streams() {
    use super::math_world::{
        make_stream, register_stream_doubles, FAKE_STREAM_REG_OBJ, FAKE_STREAM_REG_STR,
        ROUNDING_BY_THREAD,
    };
    let stream = |e: &mut Engine, c: &Case| {
        tag_world(e);
        register_stream_doubles(e);
        let stream = make_stream(e, 0x1402_0007, 0x0341_1010, 0x0341_1020, 0);
        e.register(0x0341_1010, |e, a| {
            e.mem.set_u32(a[1], 0x8000_0102);
            a[2].into_ret()
        });
        e.register(0x0341_1020, |_, a| a[2].into_ret());
        e.register(0x00a8_9af0, |_, _| Ret::default());
        for (slot, result) in [
            (FAKE_STREAM_REG_OBJ, c.word(0)),
            (FAKE_STREAM_REG_STR, c.word(1)),
        ] {
            e.register_double(slot, move |_, _| result.into_ret());
        }
        vec![make_integers(e, None, 0x7f80_0001), stream]
    };
    Diff::new(entry!(0x00c4_30d0, flags::load(Ptr, Ptr)))
        .family(&NIMAIN)
        .family(&engine_typed::animation::ANIMATION)
        .goes_by_address(&[0x00a8_9af0])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Flag, Input::Flag])
        .setup(stream)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c4_30f0, flags::link(Ptr, Ptr)))
        .family(&NIMAIN)
        .family(&engine_typed::animation::ANIMATION)
        .goes_by_address(&[0x00a8_9af0])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Flag, Input::Flag])
        .setup(stream)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c4_3110, flags::register(Ptr, Ptr) -> bool))
        .family(&NIMAIN)
        .family(&engine_typed::animation::ANIMATION)
        .goes_by_address(&[0x00a8_9af0])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Flag, Input::Flag])
        .setup(stream)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c4_3140, flags::save(Ptr, Ptr)))
        .family(&NIMAIN)
        .family(&engine_typed::animation::ANIMATION)
        .goes_by_address(&[0x00a8_9af0])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Flag, Input::Flag])
        .setup(stream)
        .run()
        .assert_same();
}

fn texture_world(e: &mut Engine) {
    tag_world(e);
    e.map(0x0107_1000, 0x1000);
    let table = 0x0107_1aec;
    e.mem.set_u32(table + 4, 0x0341_2304);
    e.mem.set_u32(table + 8, 0x0341_2308);
    e.mem.set_u32(table + 12, 0x0341_230c);
    e.register(0x0341_2304, |e, a| e.mem.alloc(a[1] * 4).into_ret());
    e.register(0x0341_2308, |e, a| {
        e.mem.set_u32(a[1], 0xdead_beef);
        Ret::default()
    });
    e.register(0x0341_230c, |e, a| {
        let dest = e.mem.alloc(4 * a[2]);
        for i in 0..e.mem.u32(a[0] + 8).min(a[2]) {
            e.mem.set_u32(dest + 4 * i, e.mem.u32(a[1] + 4 * i));
        }
        dest.into_ret()
    });
    e.register(0x0341_2354, |_, _| 1u32.into_ret());
}

/// `0042fb60` moving `count` words, the same on all three sides: the exe moves each with `memmove`,
/// the typed body copies the words itself.
fn move_words(e: &mut Engine) {
    e.register(0x0042_fb60, |e, a| {
        let (dst, src, count) = (a[1], a[2], a[3]);
        let order: Vec<u32> = if dst < src {
            (0..count).collect()
        } else {
            (0..count).rev().collect()
        };
        for i in order {
            let word = e.mem.u32(src + 4 * i);
            e.mem.set_u32(dst + 4 * i, word);
        }
        Ret::default()
    });
}

fn texture(e: &mut Engine, count: u32, capacity: u32) -> u32 {
    let data = e.mem.alloc(0x1c);
    let buffer = if capacity == 0 {
        0
    } else {
        e.mem.alloc(4 * capacity)
    };
    e.mem.set_u32(data + 8, e.mem.u32(e.mem.u32(0x0120_4374)));
    e.mem.set_u32(data + 12, 0x0107_1aec);
    e.mem.set_u32(data + 16, buffer);
    e.mem.set_u32(data + 20, count);
    e.mem.set_u32(data + 24, capacity);
    let vt = e.mem.alloc(0x58);
    e.mem.set_u32(vt + 0x54, 0x0341_2354);
    for i in 0..count {
        let link = e.mem.alloc(12);
        e.mem.set_u32(link, vt);
        e.mem.set_u32(link + 8, 0x5150_0020 + 4 * i);
        e.mem.set_u32(buffer + 4 * i, link);
    }
    data
}

#[test]
fn texture_storage() {
    use engine_typed::{dispatch::DISPATCH, extra_data::EXTRA_DATA};
    let array_calls = &[0x0072_ba80, 0x006a_8500, 0x00ec_44d0, 0x00ec_63d0];
    Diff::new(entry!(
        0x00c5_f390,
        texture_data::resize_links(u32, u32, u8)
    ))
    .family(&NIMAIN)
    .family(&DISPATCH)
    .family_with_doubles(&EXTRA_DATA)
    .goes_by_address(array_calls)
    .inputs(&[
        Input::Of(&[0, 4, 8]),
        Input::Of(&[0, 1, 2, 3, 4, 5, 9]),
        Input::Of(&[0, 1, 0x100]),
    ])
    .setup(|e, c| {
        texture_world(e);
        move_words(e);
        vec![
            texture(e, 4.min(c.word(0)), c.word(0)) + 12,
            c.word(1),
            c.word(2),
        ]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x00c5_f500, texture_data::copy_links(u32, u32)))
        .family(&NIMAIN)
        .family(&DISPATCH)
        .family_with_doubles(&EXTRA_DATA)
        .goes_by_address(array_calls)
        .inputs(&[Input::Of(&[0, 1, 3])])
        .setup(|e, c| {
            texture_world(e);
            move_words(e);
            vec![texture(e, c.word(0), 3) + 12, texture(e, 1, 3) + 12]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00c5_f100, texture_data::equal(Ptr, u32) -> bool))
        .family(&NIMAIN)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, c| {
            texture_world(e);
            let count = if c.word(0) == 5 { 0 } else { 3 };
            let this = texture(e, count, 3);
            let other = texture(e, if c.word(0) == 1 { 1 } else { count }, 3);
            for i in 0..count {
                if c.word(0) != 2 && !(c.word(0) == 3 && i == 2) {
                    let dest = e.mem.u32(other + 16) + i * 4;
                    e.mem.set_u32(dest, e.mem.u32(e.mem.u32(this + 16) + i * 4));
                }
            }
            vec![this, if c.word(0) == 0 { 0 } else { other }]
        })
        .run()
        .assert_same();
}

#[test]
fn texture_lifetime() {
    let base = &[0x0075_3070, 0x0075_30a0, NI_NEW, 0x0072_ba80, 0x006a_8500];
    Diff::new(entry!(0x00c5_ecf0, texture_data::construct(Ptr) -> Ptr))
        .family(&NIMAIN)
        .goes_by_address(base)
        .setup(|e, _| {
            texture_world(e);
            let data = e.mem.alloc(0x1c);
            e.mem.write(data, &[0x65; 0x1c]);
            vec![data]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00c5_ed60, texture_data::destruct(Ptr)))
        .family(&NIMAIN)
        .goes_by_address(base)
        .inputs(&[Input::Of(&[0, 2])])
        .setup(|e, c| {
            texture_world(e);
            vec![texture(e, c.word(0), c.word(0))]
        })
        .run()
        .assert_same();
    let clones = |e: &mut Engine, c: &Case| {
        texture_world(e);
        let cloning = e.mem.alloc(0x10);
        let map = super::math_world::make_pointer_map(e, &[]);
        e.mem.set_u32(cloning, map);
        e.register(NI_NEW, |e, a| e.mem.alloc(a[0]).into_ret());
        vec![texture(e, c.word(0), 3), cloning]
    };
    Diff::new(entry!(0x00c5_ee00, texture_data::create_clone(Ptr, u32) -> Ptr))
        .family(&NIMAIN)
        .family_with_doubles(&engine_typed::dispatch::DISPATCH)
        .goes_by_address(base)
        .inputs(&[Input::Of(&[0, 3])])
        .setup(clones)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00c5_ee90,
        texture_data::copy_members(Ptr, Ptr, u32)
    ))
    .family(&NIMAIN)
    .family_with_doubles(&engine_typed::dispatch::DISPATCH)
    .goes_by_address(base)
    .inputs(&[Input::Of(&[0, 3])])
    .setup(move |e, c| {
        let mut a = clones(e, c);
        a.insert(1, texture(e, 1, 3));
        a
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x00c5_f190, texture_data::viewer(Ptr, Ptr)))
        .family(&NIMAIN)
        .family_with_doubles(&engine_typed::dispatch::DISPATCH)
        .family_with_doubles(&engine_typed::ai::AI)
        .goes_by_address(&[STRINGS_SET_AT, NI_ALLOC, 0x0096_a610])
        .inputs(&[Input::Of(&[0, 3])])
        .setup(|e, c| {
            texture_world(e);
            all_viewer_doubles(e);
            e.map(0x010c_3000, 0x1000);
            e.mem.set_u32(0x0120_4378, 0x5151_0040);
            e.mem.set_u32(0x011f_4a80, 0x5151_0044);
            // The links' texture names (`texture` points them at 51500020 on).
            e.map(0x5150_0000, 0x1000);
            vec![texture(e, c.word(0), 3), make_viewer_strings(e, 8, 3)]
        })
        .run()
        .assert_same();
}

#[test]
fn texture_streams() {
    use super::math_world::{
        make_stream, register_stream_doubles, FAKE_STREAM_REG_OBJ, FAKE_STREAM_REG_STR,
    };
    let world = |e: &mut Engine, c: &Case| {
        texture_world(e);
        register_stream_doubles(e);
        let count = c.word(0);
        let stream = make_stream(e, 0x1402_0007, 0x0341_2410, 0x0341_2420, 0x0341_2430);
        e.register_double(0x0341_2410, move |e, a| {
            e.mem.set_u32(a[1], count);
            a[2].into_ret()
        });
        e.register(0x0341_2420, |_, a| a[2].into_ret());
        e.register(0x0341_2430, |_, _| Ret::default());
        e.register(0x00a8_9af0, |_, _| Ret::default());
        let mut next = 0x6500u32;
        e.register_double(0x00a6_3430, move |_, _| {
            next += 4;
            next.into_ret()
        });
        vec![texture(e, count, 3), stream]
    };
    let sizes = &[Input::Of(&[0, 3])];
    Diff::new(entry!(0x00c5_ef50, texture_data::load(Ptr, Ptr)))
        .family(&NIMAIN)
        .family(&engine_typed::anim_keys::ANIM_KEYS)
        .goes_by_address(&[0x00a8_9af0, 0x0084_54f0])
        .inputs(sizes)
        .setup(move |e, c| {
            let mut args = world(e, c);
            args[0] = texture(e, 0, 0);
            args
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00c5_efb0, texture_data::link(Ptr, Ptr)))
        .family(&NIMAIN)
        .inputs(sizes)
        .setup(world)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c5_f010, texture_data::register(Ptr, Ptr) -> bool))
        .family(&NIMAIN)
        .inputs(&[sizes[0], Input::Flag, Input::Flag])
        .setup(move |e, c| {
            let args = world(e, c);
            for (slot, result) in [
                (FAKE_STREAM_REG_OBJ, c.word(1)),
                (FAKE_STREAM_REG_STR, c.word(2)),
            ] {
                e.register_double(slot, move |_, _| result.into_ret());
            }
            args
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00c5_f080, texture_data::save(Ptr, Ptr)))
        .family(&NIMAIN)
        .family(&engine_typed::cell_refs::CELL_REFS)
        .goes_by_address(&[0x00a8_9af0, 0x008d_8b00, 0x0044_e0f0])
        .inputs(sizes)
        .setup(world)
        .run()
        .assert_same();
}
