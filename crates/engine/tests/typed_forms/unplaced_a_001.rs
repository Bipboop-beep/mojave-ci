//! Differential tests for batch `unplaced-a-001` (`engine_typed::forms::unplaced_a_001`):
//! `BGSHungerStage`, `BGSSleepDeprevationStage`, their global stage tables, and `AlchemyItem`
//! constructor and flag helpers.

#[path = "../gamebryo/configure.rs"]
mod configure;
use configure::Configure;

#[path = "../bs_test_support/unplaced.rs"]
mod support;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::{
    ai, crt, dispatch,
    forms::{self, unplaced_a_001},
    magic, main_unit, pathing, scene, scripts,
};
use std::cell::RefCell;
use std::rc::Rc;
use support::{alloc_filled, CallCount};

const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];

const HUNGER_COUNT: u32 = 0x011c_3198;
const HUNGER_ARRAY: u32 = 0x011c_319c;
const SLEEP_COUNT: u32 = 0x011c_31b0;
const SLEEP_ARRAY: u32 = 0x011c_31b4;

const OPERATOR_NEW: u32 = 0x0040_1000;
const OPERATOR_DELETE: u32 = 0x0040_1030;
const SET_FORM_TYPE: u32 = 0x004f_15a0;
const TESFORM_CONSTRUCT: u32 = 0x0048_3370;
const FORM_COUNT: u32 = 0x011c_54bc;
const TESFORM_FORM_BY_ID: u32 = 0x0048_39c0;
const TESFORM_SET_FLAG_8: u32 = 0x0048_4ab0;
const TESFORM_GET_FILE: u32 = 0x0048_4e60;
const TESFORM_LOAD_FORM: u32 = 0x0048_5110;
const TESFORM_COPY_ALL: u32 = 0x0048_51b0;
const TESFORM_COMPARE_ALL: u32 = 0x0048_5270;
const TESFORM_ADD_COMPILE_INDEX: u32 = 0x0048_5d50;
const TESFORM_LOAD_DATA: u32 = 0x0048_61f0;
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
const GET_TES_FORM: u32 = 0x0047_2660;
const GET_TES_CHUNK: u32 = 0x0047_26b0;
const NEXT_CHUNK: u32 = 0x0047_26f0;
const READ_SIZED_CHUNK: u32 = 0x0047_2890;
const CHUNK_SIZE: u32 = 0x0040_1660;
const NEEDS_SWAP: u32 = 0x0040_1680;
const SWAP_PAIR: u32 = 0x0046_2230;
const CAN_BE_POISON: u32 = 0x0040_5da0;

const CHUNK_DATA: u32 = 0x4154_4144;
const CHUNK_EDID: u32 = 0x4449_4445;
const CHUNK_OBND: u32 = 0x444e_424f;

fn setup_stage_globals(e: &mut Engine) {
    e.map(0x011c_3000, 0x1000);
    e.map(0x011c_5000, 0x1000);
    e.map(0x011d_d000, 0x1000);
    e.map(0x011d_e000, 0x1000);
    e.mem.set_u32(FORM_COUNT, 2);
    e.register_double(OPERATOR_NEW, |e, a| alloc_filled(e, a[0].max(4)).into_ret());
    e.register_double(OPERATOR_DELETE, |_, _| Ret::default());
}

fn make_stage(e: &mut Engine, threshold: u32, spell: u32) -> u32 {
    let at = alloc_filled(e, 0x20);
    e.mem.set_u32(at + 0x08, 0);
    e.mem.set_u32(at + 0x0c, 0);
    e.mem.set_u32(at + 0x10, 0);
    e.mem.set_u32(at + 0x14, 0);
    e.mem.set_u32(at + 0x18, threshold);
    e.mem.set_u32(at + 0x1c, spell);
    at
}

fn write_table(e: &mut Engine, count_addr: u32, array_addr: u32, items: &[u32]) {
    let buf = if items.is_empty() {
        0
    } else {
        let p = e.mem.alloc(4 * items.len() as u32);
        for (i, &item) in items.iter().enumerate() {
            e.mem.set_u32(p + 4 * i as u32, item);
        }
        p
    };
    e.set_global::<u32>(count_addr, items.len() as u32);
    e.set_global::<u32>(array_addr, buf);
}

#[test]
fn stage_data_construct_and_initialize_data() {
    Diff::new(entry!(
        0x0040_19f0,
        unplaced_a_001::stage_data_construct(Ptr) -> Ptr
    ))
    .family(&forms::FORMS)
    .family(&main_unit::MAIN)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, _| vec![alloc_filled(e, 0x20)])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0040_1b20,
        unplaced_a_001::stage_initialize_data(Ptr)
    ))
    .family(&forms::FORMS)
    .family(&scripts::SCRIPTS)
    .family(&main_unit::MAIN)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, _| vec![alloc_filled(e, 0x20)])
    .run()
    .assert_same();
}

#[test]
fn stage_constructors() {
    let construct = |d: Diff| {
        d.family_with_doubles(&forms::FORMS)
            .family(&scripts::SCRIPTS)
            .family(&main_unit::MAIN)
            .inputs(&[Input::Of(&[0, 1])])
            .setup(|e, _| {
                e.register_double(TESFORM_CONSTRUCT, |_, a| a[0].into_ret());
                e.register_double(SET_FORM_TYPE, |_, _| Ret::default());
                vec![alloc_filled(e, 0x20)]
            })
    };
    Diff::new(entry!(0x0040_1a10, unplaced_a_001::hunger_stage_construct(Ptr) -> Ptr))
        .with(construct)
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_20f0, unplaced_a_001::sleep_stage_construct(Ptr) -> Ptr))
        .with(construct)
        .run()
        .assert_same();
}

#[test]
fn stage_destructors_and_clear_data() {
    let delete = |d: Diff, count_addr: u32, array_addr: u32| {
        d.family(&forms::FORMS)
            .family(&scene::SCENE)
            .family_with_doubles(&crt::CRT)
            .goes_by_address(&[OPERATOR_DELETE])
            .ignore_calls(super::IN_PLACE)
            .inputs(&[Input::Of(&[0, 1, 2, 3])])
            .setup(move |e, c| {
                setup_stage_globals(e);
                let a = make_stage(e, 250, 0);
                let b = make_stage(e, 120, 0);
                write_table(e, count_addr, array_addr, &[a, b]);
                vec![a, c.word(0)]
            })
    };
    Diff::new(
        entry!(0x0040_1a90, unplaced_a_001::hunger_stage_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .with(|d| delete(d, HUNGER_COUNT, HUNGER_ARRAY))
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0040_2170, unplaced_a_001::sleep_stage_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .with(|d| delete(d, SLEEP_COUNT, SLEEP_ARRAY))
    .run()
    .assert_same();
    let destruct = |d: Diff, count_addr: u32, array_addr: u32| {
        d.family(&forms::FORMS)
            .family(&scene::SCENE)
            .family_with_doubles(&crt::CRT)
            .goes_by_address(&[OPERATOR_DELETE])
            .ignore_calls(super::IN_PLACE)
            .inputs(&[Input::Of(&[0, 1])])
            .setup(move |e, c| {
                setup_stage_globals(e);
                let a = make_stage(e, 310, 0);
                let b = make_stage(e, 140, 0);
                if c.word(0) == 0 {
                    write_table(e, count_addr, array_addr, &[a, b]);
                } else {
                    write_table(e, count_addr, array_addr, &[b]);
                }
                vec![a]
            })
    };
    Diff::new(entry!(
        0x0040_1ac0,
        unplaced_a_001::hunger_stage_destruct(Ptr)
    ))
    .with(|d| destruct(d, HUNGER_COUNT, HUNGER_ARRAY))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0040_21a0,
        unplaced_a_001::sleep_stage_destruct(Ptr)
    ))
    .with(|d| destruct(d, SLEEP_COUNT, SLEEP_ARRAY))
    .run()
    .assert_same();
    let clear_data = |d: Diff, count_addr: u32, array_addr: u32| {
        d.family(&forms::FORMS)
            .family_with_doubles(&crt::CRT)
            .goes_by_address(&[OPERATOR_DELETE])
            .inputs(&[Input::Of(&[0, 1])])
            .setup(move |e, c| {
                setup_stage_globals(e);
                let a = make_stage(e, 200, 0);
                let b = make_stage(e, 100, 0);
                if c.word(0) == 0 {
                    write_table(e, count_addr, array_addr, &[a, b]);
                } else {
                    write_table(e, count_addr, array_addr, &[b]);
                }
                vec![a]
            })
    };
    Diff::new(entry!(
        0x0040_1b40,
        unplaced_a_001::hunger_stage_clear_data(Ptr)
    ))
    .with(|d| clear_data(d, HUNGER_COUNT, HUNGER_ARRAY))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0040_2200,
        unplaced_a_001::sleep_stage_clear_data(Ptr)
    ))
    .with(|d| clear_data(d, SLEEP_COUNT, SLEEP_ARRAY))
    .run()
    .assert_same();
}

#[test]
fn stage_init_item() {
    let initialize = |d: Diff, count_addr: u32, array_addr: u32| {
        d.family_with_doubles(&forms::FORMS)
            .family(&dispatch::DISPATCH)
            .family(&pathing::PATHING)
            .family(&scripts::SCRIPTS)
            .family_with_doubles(&crt::CRT)
            .goes_by_address(&[OPERATOR_DELETE])
            .inputs(&[Input::Of(&[0, 1, 2])])
            .setup(move |e, c| {
                setup_stage_globals(e);
                e.register_double(TESFORM_GET_FILE, |_, _| 0x0555u32.into_ret());
                e.register_double(TESFORM_ADD_COMPILE_INDEX, |e, a| {
                    let cur = e.mem.u32(a[0]);
                    e.mem.set_u32(a[0], cur | 0x0200_0000);
                    Ret::default()
                });
                e.register_double(TESFORM_FORM_BY_ID, |_, a| (a[0] + 0x1000).into_ret());
                e.register_double(DYNAMIC_CAST, |_, a| (a[0] + 0x10).into_ret());
                let existing = make_stage(e, 180, 0);
                write_table(e, count_addr, array_addr, &[existing]);
                let (flags, spell) = match c.word(0) {
                    0 => (8u32, 0x42u32),
                    1 => (0u32, 0u32),
                    _ => (0u32, 0x42u32),
                };
                let stage = make_stage(e, 240, spell);
                e.mem.set_u32(stage + 0x08, flags);
                vec![stage]
            })
    };
    Diff::new(entry!(
        0x0040_1b60,
        unplaced_a_001::hunger_stage_init_item(Ptr)
    ))
    .with(|d| initialize(d, HUNGER_COUNT, HUNGER_ARRAY))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0040_2220,
        unplaced_a_001::sleep_stage_init_item(Ptr)
    ))
    .with(|d| initialize(d, SLEEP_COUNT, SLEEP_ARRAY))
    .run()
    .assert_same();
}

#[test]
fn stage_copy_and_compare() {
    let copy_stage = |d: Diff| {
        d.family_with_doubles(&forms::FORMS)
            .family(&scripts::SCRIPTS)
            .family_with_doubles(&crt::CRT)
            .inputs(&[Input::Of(&[0, 1])])
            .setup(|e, c| {
                let cast_ok = c.word(0) != 0;
                e.register_double(DYNAMIC_CAST, move |_, a| {
                    if cast_ok { a[0] } else { 0 }.into_ret()
                });
                e.register_double(TESFORM_COPY_ALL, |_, _| Ret::default());
                let dst = make_stage(e, 10, 20);
                let src = make_stage(e, 0x1234_5678, 0x9abc_def0);
                vec![dst, src]
            })
    };
    Diff::new(entry!(
        0x0040_1bf0,
        unplaced_a_001::hunger_stage_copy(Ptr, Ptr)
    ))
    .with(copy_stage)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0040_22b0,
        unplaced_a_001::sleep_stage_copy(Ptr, Ptr)
    ))
    .with(copy_stage)
    .run()
    .assert_same();
    let compare_stages = |d: Diff| {
        d.family_with_doubles(&forms::FORMS)
            .family(&scripts::SCRIPTS)
            .family_with_doubles(&crt::CRT)
            .inputs(&[Input::Of(&[0, 1, 2, 3])])
            .setup(|e, c| {
                let mode = c.word(0);
                e.register_double(DYNAMIC_CAST, move |_, a| {
                    if mode == 0 { 0 } else { a[0] }.into_ret()
                });
                e.register_double(TESFORM_COMPARE_ALL, move |_, _| {
                    if mode == 1 { 1u32 } else { 0u32 }.into_ret()
                });
                let lhs = make_stage(e, 400, 0x1122_3344);
                let rhs = if mode == 2 {
                    make_stage(e, 400, 0x5566_7788)
                } else {
                    make_stage(e, 400, 0x1122_3344)
                };
                vec![lhs, rhs]
            })
    };
    Diff::new(entry!(0x0040_1c50, unplaced_a_001::hunger_stage_compare(Ptr, Ptr) -> bool))
        .with(compare_stages)
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_2310, unplaced_a_001::sleep_stage_compare(Ptr, Ptr) -> bool))
        .with(compare_stages)
        .run()
        .assert_same();
}

#[test]
fn stage_load() {
    let load_stage = |d: Diff, expected_type: u32, count: CallCount| {
        d.family_with_doubles(&forms::FORMS)
            .family(&scripts::SCRIPTS)
            .inputs(&[Input::Of(&[0, 1, 2])])
            .setup(move |e, c| {
                let mode = c.word(0);
                let chunks: Vec<(u32, u32)> = match mode {
                    0 => vec![],
                    1 => vec![
                        (CHUNK_EDID, 12),
                        (CHUNK_OBND, 12),
                        (CHUNK_DATA, 8),
                        (0x5453_4554, 4),
                    ],
                    _ => vec![(CHUNK_DATA, 8), (0, 0)],
                };
                let record = count.expect(chunks.len());
                let state = Rc::new(RefCell::new((chunks, 0usize)));
                let form_type = if mode == 0 {
                    expected_type ^ 1
                } else {
                    expected_type
                };
                e.register_double(GET_TES_FORM, move |_, _| form_type.into_ret());
                e.register_double(TESFORM_LOAD_FORM, |_, _| Ret::default());
                e.register_double(TESFORM_SET_FLAG_8, |_, _| Ret::default());
                let s = state.clone();
                e.register_double(GET_TES_CHUNK, move |_, _| {
                    record();
                    let s = s.borrow();
                    s.0.get(s.1).map_or(0, |x| x.0).into_ret()
                });
                let s = state.clone();
                e.register_double(CHUNK_SIZE, move |_, _| {
                    let s = s.borrow();
                    s.0[s.1].1.into_ret()
                });
                let s = state;
                e.register_double(NEXT_CHUNK, move |_, _| {
                    let mut s = s.borrow_mut();
                    s.1 += 1;
                    (s.1 < s.0.len()).into_ret()
                });
                e.register_double(READ_SIZED_CHUNK, |e, a| {
                    e.mem.set_u32(a[1], 0x4142_4344);
                    true.into_ret()
                });
                e.register_double(TESFORM_LOAD_DATA, |e, a| {
                    e.mem.set_u32(a[2], 0x1122_3344);
                    e.mem.set_u32(a[2] + 4, 0x5566_7788);
                    Ret::default()
                });
                let swap = mode == 2;
                e.register_double(NEEDS_SWAP, move |_, _| u32::from(swap).into_ret());
                e.register_double(SWAP_PAIR, |e, a| {
                    let w0 = e.mem.u32(a[0]).swap_bytes();
                    let w1 = e.mem.u32(a[0] + 4).swap_bytes();
                    e.mem.set_u32(a[0], w0);
                    e.mem.set_u32(a[0] + 4, w1);
                    Ret::default()
                });
                let vtable = e.mem.alloc(0x140);
                e.mem.set_u32(vtable + 0x18, 0x0610_0018);
                e.mem.set_u32(vtable + 0xe0, 0x0610_00e0);
                e.mem.set_u32(vtable + 0x134, 0x0610_0134);
                for slot in [0x0610_0018u32, 0x0610_00e0, 0x0610_0134] {
                    e.register_double(slot, |_, _| Ret::default());
                }
                let this = make_stage(e, 10, 20);
                e.mem.set_u32(this, vtable);
                let file = alloc_filled(e, 0x40);
                vec![this, file]
            })
    };
    let reads = CallCount::default();
    Diff::new(entry!(0x0040_1cd0, unplaced_a_001::hunger_stage_load(Ptr, Ptr) -> bool))
        .with(|d| load_stage(d, 0x77, reads.clone()))
        .run()
        .assert_same();
    reads.assert_complete();
    let reads = CallCount::default();
    Diff::new(entry!(0x0040_2390, unplaced_a_001::sleep_stage_load(Ptr, Ptr) -> bool))
        .with(|d| load_stage(d, 0x78, reads.clone()))
        .run()
        .assert_same();
    reads.assert_complete();
}

#[test]
fn stage_table_insert_remove_at_and_alloc() {
    Diff::new(entry!(
        0x0040_24e0,
        unplaced_a_001::alloc_zeroed_word_array(u32) -> u32
    ))
    .family(&forms::FORMS)
    .family_with_doubles(&crt::CRT)
    .inputs(&[Input::Of(&[0, 1, 5])])
    .setup(|e, c| {
        setup_stage_globals(e);
        vec![c.word(0)]
    })
    .run()
    .assert_same();

    let insert_stage = |d: Diff, count_addr: u32, array_addr: u32| {
        d.family(&forms::FORMS)
            .family(&scripts::SCRIPTS)
            .family_with_doubles(&crt::CRT)
            .goes_by_address(&[OPERATOR_DELETE])
            .inputs(&[Input::Of(&[0, 1, 2, 3])])
            .setup(move |e, c| {
                setup_stage_globals(e);
                let mode = c.word(0);
                let (existing, new_threshold) = match mode {
                    0 => (vec![], 175u32),
                    1 => (vec![make_stage(e, 300, 0), make_stage(e, 150, 0)], 420u32),
                    2 => (
                        vec![
                            make_stage(e, 300, 0),
                            make_stage(e, 200, 0),
                            make_stage(e, 100, 0),
                        ],
                        205u32,
                    ),
                    _ => (vec![make_stage(e, 300, 0), make_stage(e, 150, 0)], 45u32),
                };
                write_table(e, count_addr, array_addr, &existing);
                let stage = make_stage(e, new_threshold, 0);
                vec![stage]
            })
    };
    Diff::new(entry!(
        0x0040_1e20,
        unplaced_a_001::hunger_stage_insert(Ptr)
    ))
    .with(|d| insert_stage(d, HUNGER_COUNT, HUNGER_ARRAY))
    .run()
    .assert_same();
    Diff::new(entry!(0x0040_2550, unplaced_a_001::sleep_stage_insert(Ptr)))
        .with(|d| insert_stage(d, SLEEP_COUNT, SLEEP_ARRAY))
        .run()
        .assert_same();
    let remove_stage = |d: Diff, count_addr: u32, array_addr: u32| {
        d.family(&forms::FORMS)
            .family_with_doubles(&crt::CRT)
            .goes_by_address(&[OPERATOR_DELETE])
            .inputs(&[Input::Of(&[0, 1, 2, 3])])
            .setup(move |e, c| {
                setup_stage_globals(e);
                let a = make_stage(e, 300, 0);
                let b = make_stage(e, 200, 0);
                let d = make_stage(e, 100, 0);
                let missing = make_stage(e, 50, 0);
                let target = match c.word(0) {
                    0 => {
                        write_table(e, count_addr, array_addr, &[]);
                        a
                    }
                    1 => {
                        write_table(e, count_addr, array_addr, &[a, b, d]);
                        missing
                    }
                    2 => {
                        write_table(e, count_addr, array_addr, &[a, b, d]);
                        b
                    }
                    _ => {
                        write_table(e, count_addr, array_addr, &[a]);
                        a
                    }
                };
                vec![target]
            })
    };
    Diff::new(entry!(
        0x0040_1f20,
        unplaced_a_001::hunger_stage_remove(Ptr)
    ))
    .with(|d| remove_stage(d, HUNGER_COUNT, HUNGER_ARRAY))
    .run()
    .assert_same();
    Diff::new(entry!(0x0040_2650, unplaced_a_001::sleep_stage_remove(Ptr)))
        .with(|d| remove_stage(d, SLEEP_COUNT, SLEEP_ARRAY))
        .run()
        .assert_same();
    let lookup_stage = |d: Diff, count_addr: u32, array_addr: u32| {
        d.family(&forms::FORMS)
            .inputs(&[Input::Of(&[0, 1, 2, 3, u32::MAX])])
            .setup(move |e, c| {
                setup_stage_globals(e);
                write_table(e, count_addr, array_addr, &[0x1111, 0x2222, 0x3333]);
                vec![c.word(0)]
            })
    };
    Diff::new(entry!(0x0040_20b0, unplaced_a_001::hunger_stage_at(u32) -> u32))
        .with(|d| lookup_stage(d, HUNGER_COUNT, HUNGER_ARRAY))
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_27e0, unplaced_a_001::sleep_stage_at(u32) -> u32))
        .with(|d| lookup_stage(d, SLEEP_COUNT, SLEEP_ARRAY))
        .run()
        .assert_same();
}

#[test]
fn stage_for_value() {
    const VALUES: &[u32] = &[
        2_147_483_648.0f32.to_bits(),
        2_147_483_904.0f32.to_bits(),
        300.375f32.to_bits(),
        300.0f32.to_bits(),
        299.875f32.to_bits(),
        173.125f32.to_bits(),
        173.0f32.to_bits(),
        172.625f32.to_bits(),
        41.0f32.to_bits(),
        13.75f32.to_bits(),
        (-0.25f32).to_bits(),
        f32::NAN.to_bits(),
        0x7f80_1234,
        f32::INFINITY.to_bits(),
        f32::NEG_INFINITY.to_bits(),
    ];

    let select_stage = |d: Diff, count_addr: u32, array_addr: u32| {
        d.family(&forms::FORMS)
            .family(&ai::AI)
            .control_words(ROUNDING_BY_THREAD)
            .inputs(&[Input::Of(VALUES), Input::Of(&[0, 1, 2])])
            .setup(move |e, c| {
                setup_stage_globals(e);
                let high = make_stage(e, if c.word(1) == 1 { 0x8000_0001 } else { 300 }, 0);
                let mid = make_stage(e, 173, 0);
                let low = make_stage(e, 41, 0);
                let rows = [high, 0, mid, low];
                write_table(
                    e,
                    count_addr,
                    array_addr,
                    if c.word(1) == 2 { &[] } else { &rows },
                );
                vec![c.word(0)]
            })
    };
    Diff::new(entry!(0x0040_2030, unplaced_a_001::hunger_stage_for_value(u32) -> u32))
        .with(|d| select_stage(d, HUNGER_COUNT, HUNGER_ARRAY))
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_2760, unplaced_a_001::sleep_stage_for_value(u32) -> u32))
        .with(|d| select_stage(d, SLEEP_COUNT, SLEEP_ARRAY))
        .run()
        .assert_same();
}

#[test]
fn alchemy_item_constructor_and_flags() {
    Diff::new(entry!(
        0x0040_2820,
        unplaced_a_001::alchemy_item_construct(Ptr) -> Ptr
    ))
    .family(&engine_core::typed::leaf::LEAVES)
    .family(&forms::FORMS)
    .family(&magic::MAGIC)
    .family(&dispatch::DISPATCH)
    .family(&ai::AI)
    .family(&scene::SCENE)
    .ignore_calls(super::IN_PLACE)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        e.map(super::DATA_HANDLER & !0xfff, 0x1000);
        e.map(0x011c_5000, 0x1000);
        // The embedded message icon invokes TESTexture::InitializeDataComponent via slot zero.
        e.put_vtable(super::ICON_VTABLE, &[0x0048_e340]);
        // TESBoundObject initializes its default bound on first construction.
        e.map(0x011c_9000, 0x1000);
        e.map(0x011d_d000, 0x1000);
        e.map(0x011d_e000, 0x1000);
        // TESForm skips ID allocation with no handler or with the no-IDs byte set.
        if c.word(0) != 0 {
            let handler = alloc_filled(e, 0x624);
            e.mem.set_u8(handler + 0x620, 1);
            e.mem.set_u32(super::DATA_HANDLER, handler);
        }
        e.mem.set_u8(0x011c_54b8, 1);
        e.mem.set_u32(FORM_COUNT, 2);
        e.register(SET_FORM_TYPE, |_, _| Ret::default());
        vec![alloc_filled(e, 0xd8)]
    })
    .ignore_calls(super::OB_OWN_IN_PLACE)
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0040_2990,
        unplaced_a_001::form_set_listed_flag_wrapper(Ptr, u8)
    ))
    .goes_by_address(super::LOCKFREE_HELPERS)
    .with(super::forms_cases)
    .inputs(&[
        Input::Of(&[0, 1, 2, 0xff]),
        Input::Of(&[0, 2, 0x4000, 0x4002]),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, c| {
        super::world(e);
        let form = super::form(e, 0x20, c.word(1), 0x14);
        super::registries(e, false, c.word(2), false, false, form);
        vec![form, c.word(0)]
    })
    .goes_by_address(super::NATIVES_BY_ADDRESS)
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0040_29b0,
        unplaced_a_001::alchemy_item_is_auto_calc(Ptr) -> u32
    ))
    .family(&forms::FORMS)
    .inputs(&[Input::Of(&[0x00, 0x01, 0x02, 0x6b, 0xfe, 0xff])])
    .setup(|e, c| {
        let item = alloc_filled(e, 0xd8);
        e.mem.set_u8(item + 0xbc, c.word(0) as u8);
        vec![item]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0040_29d0,
        unplaced_a_001::alchemy_item_has_flag(Ptr, u32) -> u32
    ))
    .family(&forms::FORMS)
    .inputs(&[
        Input::Of(&[0x00, 0x01, 0x06, 0x6b, 0xff]),
        Input::Of(&[0, 1, 2, 4, 0x109]),
    ])
    .setup(|e, c| {
        let item = alloc_filled(e, 0xd8);
        e.mem.set_u8(item + 0xbc, c.word(0) as u8);
        vec![item, c.word(1)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0040_29f0,
        unplaced_a_001::alchemy_item_set_auto_calc(Ptr, u8)
    ))
    .family(&forms::FORMS)
    .inputs(&[
        Input::Of(&[0x00, 0x01, 0x80, 0x81]),
        Input::Of(&[0, 1, 2, 0x100]),
    ])
    .setup(|e, c| {
        let item = alloc_filled(e, 0xd8);
        e.mem.set_u8(item + 0xbc, c.word(0) as u8);
        vec![item, c.word(1)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0040_2a20,
        unplaced_a_001::alchemy_item_set_flag(Ptr, u32, u8)
    ))
    .family(&forms::FORMS)
    .inputs(&[
        Input::Of(&[0x11, 0x6b, 0xff]),
        Input::Of(&[0x01, 0x0f06]),
        Input::Of(&[0, 1, 0x100]),
    ])
    .setup(|e, c| {
        let item = alloc_filled(e, 0xd8);
        e.mem.set_u8(item + 0xbc, c.word(0) as u8);
        vec![item, c.word(1), c.word(2)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0040_2ae0,
        unplaced_a_001::alchemy_item_is_medicine(Ptr) -> u32
    ))
    .family(&forms::FORMS)
    .inputs(&[Input::Of(&[0x00, 0x02, 0x04, 0x06, 0xff])])
    .setup(|e, c| {
        let item = alloc_filled(e, 0xd8);
        e.mem.set_u8(item + 0xbc, c.word(0) as u8);
        vec![item + 0x3c]
    })
    .run()
    .assert_same();
}

#[test]
fn food_flag_and_poison_check() {
    Diff::new(entry!(
        0x0040_2a90,
        unplaced_a_001::alchemy_item_is_food(Ptr) -> bool
    ))
    .family(&forms::FORMS)
    .family_with_doubles(&magic::MAGIC)
    .inputs(&[Input::Of(&[0x00, 0x02, 0x06]), Input::Of(&[0, 1])])
    .setup(|e, c| {
        let poison = c.word(1) != 0;
        e.register_double(CAN_BE_POISON, move |_, _| poison.into_ret());
        let item = alloc_filled(e, 0xd8);
        e.mem.set_u8(item + 0xbc, c.word(0) as u8);
        vec![item + 0x3c]
    })
    .run()
    .assert_same();
}
