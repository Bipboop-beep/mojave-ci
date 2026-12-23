//! Differential tests for `sky::unplaced_a_009` (batch `unplaced-a-009`).

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::ai::AI;
use engine_typed::cell_refs::CELL_REFS;
use engine_typed::dispatch::DISPATCH;
use engine_typed::distant_terrain::DISTANT_TERRAIN;
use engine_typed::pathing::PATHING;
use engine_typed::scene::SCENE;
use engine_typed::shader::SHADER;
use engine_typed::sky::{unplaced_a_009, SKY};

const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];

const SCALE_25: u32 = 0x0104_f2f0;
const TIMER_SCOPE_CONSTRUCT: u32 = 0x0040_4eb0;
const TIMER_SCOPE_DESTROY: u32 = 0x0040_4ee0;
const OBJECT_006FA820: u32 = 0x006f_a820;
const SET_ACCUMULATOR: u32 = 0x0066_b0d0;
const FLOAT_AT_98: u32 = 0x008d_01e0;
const DO_SUN_OCCLUSION_QUERY: u32 = 0x00b6_4bf0;
const BOUND_PASS_UPDATE: u32 = 0x00b6_4d60;
const GET_PROPERTY: u32 = 0x00a5_9d30;
const PROPERTY_KIND: u32 = 0x0044_1110;
const CAST_IF: u32 = 0x0065_3270;
const BASE_MAP_ASSIGN: u32 = 0x0063_48e0;
const FILE_NAME_ASSIGN: u32 = 0x0063_4900;

fn alloc_sentinel(e: &mut Engine, size: u32) -> u32 {
    let p = e.mem.alloc(size);
    e.mem.write(p, &vec![0x6b; size as usize]);
    p
}

#[test]
fn sun_occlusion_query_scales_radius_and_guards_branches() {
    const RADII: &[u32] = &[
        37.125f32.to_bits(),
        (-11.375f32).to_bits(),
        0.3f32.to_bits(),
        1234.567f32.to_bits(),
        0x7f80_0001, // sNaN
    ];
    Diff::new(entry!(
        0x0064_26a0,
        unplaced_a_009::sun_occlusion_query(Ptr, u32, Ptr, u32)
    ))
    .family(&SKY)
    .family_with_doubles(&SCENE)
    .family_with_doubles(&DISTANT_TERRAIN)
    .family_with_doubles(&AI)
    .family_with_doubles(&SHADER)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]), // 0: no obj, 1: flag=0, 2: acc=0, 3: full query
        Input::Of(RADII),
    ])
    .setup(|e, case| {
        e.map(0x0104_f000, 0x1000);
        e.set_global::<f64>(SCALE_25, 7.25);
        let this = alloc_sentinel(e, 0x40);
        let object = alloc_sentinel(e, 0xb0);
        let acc = alloc_sentinel(e, 0x20);
        e.mem.set_u32(object + 0x98, case.word(1));
        let mode = case.word(0);
        e.mem.set_u8(this + 0x24, u8::from(mode != 1));
        let first = alloc_sentinel(e, 0xb0);
        e.mem
            .set_u32(this + 0x10, if mode == 0 { 0 } else { first });
        e.register(OBJECT_006FA820, |e, a| e.mem.u32(a[0] + 0x10).into_ret());
        e.register(TIMER_SCOPE_CONSTRUCT, |_, a| a[0].into_ret());
        e.register(TIMER_SCOPE_DESTROY, |_, _| Ret::default());
        e.register_double(SET_ACCUMULATOR, move |e, a| {
            assert_eq!(a, &[this + 0x28, acc]);
            e.mem.set_u32(this + 0x10, object);
            e.mem.set_u32(a[0], a[1]);
            a[0].into_ret()
        });
        let mut first_read = true;
        e.register_double(FLOAT_AT_98, move |e, a| {
            assert_eq!(a, &[object]);
            e.set_global::<f64>(SCALE_25, if first_read { 25.0 } else { 12.375 });
            first_read = false;
            f64::from(f32::from_bits(e.mem.u32(a[0] + 0x98))).into_ret()
        });
        e.register(DO_SUN_OCCLUSION_QUERY, |e, a| {
            // Observe scaled-down radius at +0x98 and record it in acc+0.
            let mid = e.mem.u32(a[1] + 0x98);
            e.mem.set_u32(a[0], mid);
            e.set_global::<f64>(SCALE_25, 13.75);
            Ret::default()
        });
        let passed_acc = if mode == 2 { 0 } else { acc };
        vec![this, 0x17, passed_acc, 0x29]
    })
    .run()
    .assert_same();
}

#[test]
fn set_billboard_radius_stores_and_quiets_snan() {
    Diff::new(entry!(
        0x0064_27a0,
        unplaced_a_009::set_billboard_radius(Ptr, f32)
    ))
    .family(&SKY)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::F32])
    .setup(|e, case| {
        let this = alloc_sentinel(e, 0xb0);
        vec![this, case.f32(0).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn enable_occlusion_tests_sets_flag_and_updates_accumulator() {
    Diff::new(entry!(
        0x0064_2860,
        unplaced_a_009::enable_occlusion_tests(Ptr)
    ))
    .family(&SKY)
    .family(&leaf::LEAVES)
    .family_with_doubles(&SHADER)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let this = alloc_sentinel(e, 0x40);
        e.mem.set_u8(this + 0x24, 0);
        let acc = if case.word(0) != 0 {
            alloc_sentinel(e, 0x20)
        } else {
            0
        };
        e.mem.set_u32(this + 0x28, acc);
        e.register(BOUND_PASS_UPDATE, |e, a| {
            e.mem.set_u32(a[0], 0xdead_beef);
            Ret::default()
        });
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn disable_occlusion_tests_clears_flag_only() {
    Diff::new(entry!(
        0x0064_2890,
        unplaced_a_009::disable_occlusion_tests(Ptr)
    ))
    .family(&SKY)
    .inputs(&[Input::Of(&[0, 1, 0xff])])
    .setup(|e, case| {
        let this = alloc_sentinel(e, 0x40);
        e.mem.set_u8(this + 0x24, case.word(0) as u8);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn sun_glare_property_value_matches_kind_and_quiets_snan() {
    const VALS: &[u32] = &[
        0.375f32.to_bits(),
        (-7.125f32).to_bits(),
        13.7f32.to_bits(),
        0x7f80_0001, // sNaN
    ];
    Diff::new(entry!(
        0x0064_28b0,
        unplaced_a_009::sun_glare_property_value(Ptr) -> f32
    ))
    .family(&SKY)
    .family(&leaf::LEAVES)
    .family_with_doubles(&CELL_REFS)
    .family_with_doubles(&PATHING)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]), // Missing, wrong kind, matched, missing on final lookup.
        Input::Of(VALS),
    ])
    .setup(|e, case| {
        let this = alloc_sentinel(e, 0x30);
        let obj = alloc_sentinel(e, 0x20);
        let prop = alloc_sentinel(e, 0x80);
        e.mem.set_u32(this + 0x14, obj);
        e.mem.set_u32(prop + 0x6c, case.word(1));
        let mode = case.word(0);
        let mut lookup = 0;
        e.register_double(GET_PROPERTY, move |_, a| {
            assert_eq!(a, &[obj, 3]);
            lookup += 1;
            if mode == 0 || (mode == 3 && lookup == 3) {
                0u32
            } else {
                prop
            }
            .into_ret()
        });
        e.register_double(PROPERTY_KIND, move |_, _| {
            if mode >= 2 { 0xdu32 } else { 0x5u32 }.into_ret()
        });
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn reset_sun_billboard_textures_resets_both_matching_billboards() {
    Diff::new(entry!(
        0x0064_2940,
        unplaced_a_009::reset_sun_billboard_textures(Ptr)
    ))
    .family_with_doubles(&SKY)
    .family(&leaf::LEAVES)
    .family_with_doubles(&CELL_REFS)
    .family_with_doubles(&DISPATCH)
    .inputs(&[Input::Of(&[0, 1, 2, 3])]) // bitmask of which of +0x10/+0x14 cast succeeds
    .setup(|e, case| {
        let this = alloc_sentinel(e, 0x30);
        let obj_a = alloc_sentinel(e, 0x20);
        let obj_b = alloc_sentinel(e, 0x20);
        let prop_a = alloc_sentinel(e, 0x20);
        let prop_b = alloc_sentinel(e, 0x20);
        e.mem.set_u32(this + 0x10, obj_a);
        e.mem.set_u32(this + 0x14, obj_b);
        let mask = case.word(0);
        e.register_double(GET_PROPERTY, move |_, a| {
            if a[0] == obj_a { prop_a } else { prop_b }.into_ret()
        });
        e.register_double(CAST_IF, move |_, a| {
            if a[1] == prop_a && (mask & 1 != 0) {
                prop_a.into_ret()
            } else if a[1] == prop_b && (mask & 2 != 0) {
                prop_b.into_ret()
            } else {
                0u32.into_ret()
            }
        });
        e.register(BASE_MAP_ASSIGN, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            Ret::default()
        });
        e.register(FILE_NAME_ASSIGN, |e, a| {
            e.mem.set_u32(a[0] + 4, a[1]);
            Ret::default()
        });
        vec![this]
    })
    .run()
    .assert_same();
}
